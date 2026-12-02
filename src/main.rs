use directr::{connect, export, mcp, scene::Project, tts};
use std::path::PathBuf;

const USAGE: &str = "usage:
  directr init <project.toml>          write a starter project
  directr mcp [--file project.toml]    run the Model Context Protocol (MCP) server
  directr connect <claude|antigravity|codex|all>  register Directr MCP server
  directr tts-install [--cuda]         auto-install Ekam/Libra-TTS runtime & model
  directr tts <text> <out.wav> [--voice nina] [--style documentary] [--pace normal]
  directr <project.toml> <out> [flags]
  directr-studio [project.toml]        the visual editor

out: .gif | .mp4 (needs ffmpeg) | .png (one frame, or a sequence if the name has %04d) | .wav (audio mix only)
flags: --at SECONDS (png frame)  --size WxH  --fps N";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s.as_str()) == Some("mcp") {
        let file = args.iter().position(|a| a == "--file").and_then(|i| args.get(i + 1)).map(PathBuf::from);
        return mcp::serve(file);
    }
    if args.first().map(|s| s.as_str()) == Some("tts-install") {
        let backend = if args.iter().any(|a| a == "--cuda") {
            tts::TtsBackend::Cuda
        } else {
            tts::TtsBackend::default_for_host()
        };
        let venv = tts::install_with_progress(backend, |line| eprintln!("[libra-tts] {line}"))?;
        println!("Libra-TTS ready at {}", venv.display());
        return Ok(());
    }
    if args.first().map(|s| s.as_str()) == Some("tts") {
        let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(|s| s.as_str());
        let mut pos = vec![];
        let mut skip = false;
        for a in args.iter().skip(1) {
            if skip {
                skip = false;
            } else if a.starts_with("--") {
                skip = true;
            } else {
                pos.push(a.as_str());
            }
        }
        if pos.len() != 2 {
            return Err("usage: directr tts <text> <out.wav> [--voice nina] [--style documentary] [--pace normal]".into());
        }
        let voice = flag("--voice").unwrap_or("nina");
        let style = flag("--style").unwrap_or("documentary");
        let pace = flag("--pace").unwrap_or("normal");
        let res = tts::synthesize_to_wav(
            pos[0],
            std::path::Path::new(pos[1]),
            voice,
            style,
            pace,
            true,
            |line| eprintln!("[libra-tts] {line}"),
        )?;
        println!("wrote {} ({:.2}s)", res.path.display(), res.duration_secs);
        return Ok(());
    }
    if args.first().map(|s| s.as_str()) == Some("connect") {
        let target = args.get(1).map(|s| s.as_str()).unwrap_or("all");
        let list = match target {
            "claude" | "claude-code" => vec![connect::AgentKind::ClaudeCode],
            "antigravity" | "agy" => vec![connect::AgentKind::Antigravity],
            "codex" => vec![connect::AgentKind::Codex],
            "all" => vec![connect::AgentKind::ClaudeCode, connect::AgentKind::Antigravity, connect::AgentKind::Codex],
            other => return Err(format!("unknown agent '{other}' (use claude, antigravity, codex, or all)")),
        };
        for a in list {
            println!("{}", connect::connect(a)?);
        }
        return Ok(());
    }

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
    export::export(&p, out, at, &|_, _| true)?;
    eprintln!("wrote {out} ({} frames, {}x{} @ {}fps)", export::frame_count(&p), p.video.width, p.video.height, p.video.fps);
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
