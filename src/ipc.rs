//! Lightweight localhost HTTP+JSON bridge so `directr mcp` edits the live open project in `directr-studio`.
use crate::scene::Project;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const DEFAULT_PORT: u16 = 43821;

pub fn port() -> u16 {
    std::env::var("DIRECTR_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LiveSnapshot {
    pub connected: bool,
    pub t: f32,
    pub project: Project,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ApplyRequest {
    pub project: Project,
    pub seek: Option<f32>,
    pub note: String,
}

pub struct LiveState {
    pub snapshot: LiveSnapshot,
    pub pending_edit: Option<ApplyRequest>,
    pub wakeup: Option<Arc<dyn Fn() + Send + Sync>>,
}

pub struct LiveBridge {
    pub state: Arc<Mutex<LiveState>>,
    pub listening: bool,
}

impl LiveBridge {
    pub fn start(initial: Project, t: f32) -> Self {
        let state = Arc::new(Mutex::new(LiveState {
            snapshot: LiveSnapshot { connected: true, t, project: initial },
            pending_edit: None,
            wakeup: None,
        }));
        let addr = format!("127.0.0.1:{}", port());
        let listening = match TcpListener::bind(&addr) {
            Ok(listener) => {
                let st = state.clone();
                std::thread::spawn(move || {
                    for stream in listener.incoming().flatten() {
                        handle_conn(stream, &st);
                    }
                });
                true
            }
            Err(_) => false,
        };
        LiveBridge { state, listening }
    }

    pub fn set_wakeup(&self, f: Arc<dyn Fn() + Send + Sync>) {
        if let Ok(mut s) = self.state.lock() {
            s.wakeup = Some(f);
        }
    }

    pub fn update_snapshot(&self, proj: &Project, t: f32) {
        if let Ok(mut s) = self.state.lock() {
            if s.pending_edit.is_none() {
                s.snapshot.project = proj.clone();
                s.snapshot.t = t;
            }
        }
    }

    pub fn take_pending(&self) -> Option<ApplyRequest> {
        self.state.lock().ok()?.pending_edit.take()
    }
}

fn handle_conn(mut stream: TcpStream, state: &Arc<Mutex<LiveState>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut reader = BufReader::new(&stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");

    let mut content_len = 0usize;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).is_err() || h == "\r\n" || h == "\n" || h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            if k.trim().eq_ignore_ascii_case("Content-Length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }

    let mut body = vec![0u8; content_len.min(16 * 1024 * 1024)];
    if content_len > 0 && reader.read_exact(&mut body).is_err() {
        write_resp(&mut stream, 400, r#"{"error":"bad body"}"#);
        return;
    }

    match (method, path) {
        ("GET", "/state") => {
            let json = state
                .lock()
                .ok()
                .and_then(|s| serde_json::to_string(&s.snapshot).ok())
                .unwrap_or_else(|| r#"{"error":"lock"}"#.into());
            write_resp(&mut stream, 200, &json);
        }
        ("POST", "/apply") => match serde_json::from_slice::<ApplyRequest>(&body) {
            Ok(req) => {
                if let Ok(mut s) = state.lock() {
                    s.snapshot.project = req.project.clone();
                    if let Some(t) = req.seek {
                        s.snapshot.t = t;
                    }
                    let wake = s.wakeup.clone();
                    s.pending_edit = Some(req);
                    drop(s);
                    if let Some(w) = wake {
                        w();
                    }
                }
                write_resp(&mut stream, 200, r#"{"ok":true}"#);
            }
            Err(e) => write_resp(&mut stream, 400, &serde_json::json!({ "error": e.to_string() }).to_string()),
        },
        _ => write_resp(&mut stream, 404, r#"{"error":"not found"}"#),
    }
}

fn write_resp(stream: &mut TcpStream, code: u16, json: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let msg = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
        json.len()
    );
    let _ = stream.write_all(msg.as_bytes());
}

fn http_call(method: &str, path: &str, body: Option<&str>) -> Option<String> {
    let addr = format!("127.0.0.1:{}", port());
    let mut stream = TcpStream::connect_timeout(&addr.parse().ok()?, Duration::from_millis(450)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let payload = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw).ok()?;
    raw.split_once("\r\n\r\n").map(|(_, b)| b.to_string())
}

pub fn fetch_live() -> Option<LiveSnapshot> {
    let raw = http_call("GET", "/state", None)?;
    serde_json::from_str(&raw).ok()
}

pub fn push_live(project: &Project, seek: Option<f32>, note: impl Into<String>) -> Result<(), String> {
    let body = serde_json::to_string(&ApplyRequest {
        project: project.clone(),
        seek,
        note: note.into(),
    })
    .map_err(|e| e.to_string())?;
    let resp = http_call("POST", "/apply", Some(&body)).ok_or("Directr Studio not running")?;
    if resp.contains(r#""ok":true"#) {
        Ok(())
    } else {
        Err(resp)
    }
}
