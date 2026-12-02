mod audio;
mod canvas;
mod data;
mod scene;

use scene::{render, Project};
use std::io::Write;
use std::process::{Command, Stdio};

const USAGE: &str = "usage:\n  directr init <project.toml>          write a starter project\n  directr <project.toml> <out> [flags]\n\nout: .gif | .mp4 (needs ffmpeg) | .png (one frame, or a sequence if the name has %04d) | .wav (audio mix only)\nflags: --at SECONDS (png frame)  --size WxH  --fps N";

fn write_png(path: &str, w: usize, h: usize, rgb: &[u8]) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().and_then(|mut wr| wr.write_image_data(rgb)).map_err(|e| e.to_string())
}

/// Render frames in parallel batches; `sink` receives them in order.
fn frames(p: &Project, n: u32, mut sink: impl FnMut(u32, Vec<u8>) -> Result<(), String>) -> Result<(), String> {
    let fps = p.video.fps as f32;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as u32;
    let mut i = 0;
    while i < n {
        let end = (i + threads).min(n);
        let batch: Vec<Vec<u8>> = std::thread::scope(|s| {
            let hs: Vec<_> = (i..end).map(|f| s.spawn(move || render(p, f as f32 / fps).rgb())).collect();
            hs.into_iter().map(|h| h.join().expect("render thread panicked")).collect()
        });
        for (k, rgb) in batch.into_iter().enumerate() {
            sink(i + k as u32, rgb)?;
        }
        i = end;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).map(|i| args.get(i + 1).cloned().unwrap_or_default());
    let mut pos = vec![];
    let mut skip = false;
    for a in &args {
        if skip {
            skip = false;
        } else if a.starts_with("--") {
            skip = true;
        } else {
            pos.push(a.as_str());
        }
    }
    if pos.first() == Some(&"init") && pos.len() == 2 {
        if std::path::Path::new(pos[1]).exists() {
            return Err(format!("{} already exists", pos[1]));
        }
        std::fs::write(pos[1], include_str!("../examples/demo.toml")).map_err(|e| e.to_string())?;
        eprintln!("wrote {}; try: directr {} out.gif", pos[1], pos[1]);
        return Ok(());
    }
    if pos.len() != 2 {
        return Err(USAGE.into());
    }
    let (inp, out) = (pos[0], pos[1]);
    let src = std::fs::read_to_string(inp).map_err(|e| format!("{inp}: {e}"))?;
    let mut p: Project = toml::from_str(&src).map_err(|e| format!("{inp}: {e}"))?;
    if p.scenes.is_empty() || p.scenes.iter().any(|s| s.duration <= 0.0) {
        return Err("need at least one [[scene]], each with duration > 0".into());
    }
    if let Some(v) = flag("--size") {
        let (a, b) = v.split_once('x').ok_or("--size needs WxH, e.g. 1920x1080")?;
        p.video.width = a.parse().map_err(|_| "bad --size width")?;
        p.video.height = b.parse().map_err(|_| "bad --size height")?;
    }
    if let Some(v) = flag("--fps") {
        p.video.fps = v.parse().map_err(|_| "bad --fps")?;
    }
    let at: f32 = match flag("--at") {
        Some(v) => v.parse().map_err(|_| "--at needs a number")?,
        None => 0.0,
    };
    p.video.fps = p.video.fps.max(1);
    let (w, h, fps) = (p.video.width, p.video.height, p.video.fps);
    if w == 0 || h == 0 || w > 7680 || h > 4320 {
        return Err("video width/height must be 1..=7680 x 1..=4320".into());
    }
    let n = (p.duration() * fps as f32).round().max(1.0) as u32;
    let ext = out.rsplit('.').next().unwrap_or("").to_ascii_lowercase();

    match ext.as_str() {
        "wav" => {
            audio::mix(&p, out)?.ok_or("project has no [[audio]] tracks")?;
        }
        "png" if out.contains("%04d") => frames(&p, n, |i, rgb| {
            write_png(&out.replace("%04d", &format!("{:04}", i + 1)), w, h, &rgb)
        })?,
        "png" => write_png(out, w, h, &render(&p, at).rgb())?,
        "gif" => {
            if w > 65535 || h > 65535 {
                return Err("gif too large".into());
            }
            let f = std::fs::File::create(out).map_err(|e| format!("{out}: {e}"))?;
            let mut enc = gif::Encoder::new(f, w as u16, h as u16, &[]).map_err(|e| e.to_string())?;
            enc.set_repeat(gif::Repeat::Infinite).map_err(|e| e.to_string())?;
            let delay = (100.0 / fps as f32).round().max(2.0) as u16; // GIF delay is in 1/100 s
            frames(&p, n, |_, rgb| {
                let mut fr = gif::Frame::from_rgb_speed(w as u16, h as u16, &rgb, 10);
                fr.delay = delay;
                enc.write_frame(&fr).map_err(|e| e.to_string())
            })?;
        }
        "mp4" => {
            let wav = format!("{out}.tmp.wav");
            let has_audio = audio::mix(&p, &wav)?.is_some();
            let mut cmd = Command::new("ffmpeg");
            cmd.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s"])
                .arg(format!("{w}x{h}"))
                .args(["-r", &fps.to_string(), "-i", "-"]);
            if has_audio {
                cmd.args(["-i", &wav, "-c:a", "aac", "-shortest"]);
            }
            let spawned = cmd.args(["-pix_fmt", "yuv420p"]).arg(out).stdin(Stdio::piped()).spawn();
            let mut ff = spawned.map_err(|e| format!("could not start ffmpeg (is it on PATH?): {e}"))?;
            let mut stdin = ff.stdin.take().ok_or("no ffmpeg stdin")?;
            let res = frames(&p, n, |_, rgb| stdin.write_all(&rgb).map_err(|e| format!("ffmpeg closed early: {e}")));
            drop(stdin);
            let ok = ff.wait().map_err(|e| e.to_string())?.success();
            let _ = std::fs::remove_file(&wav);
            res?;
            if !ok {
                return Err("ffmpeg failed (mp4 needs even width/height)".into());
            }
        }
        _ => return Err(format!("unknown output type '.{ext}'\n{USAGE}")),
    }
    eprintln!("wrote {out} ({n} frames, {w}x{h} @ {fps}fps)");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
