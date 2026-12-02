mod canvas;
mod data;
mod scene;

use scene::{render, Project};
use std::io::Write;
use std::process::{Command, Stdio};

const USAGE: &str = "usage: directr <project.toml> <out.gif|out.mp4|out.png> [--at SECONDS]\n\
  .gif  built-in encoder\n  .png  single frame (at --at, default 0)\n  .mp4  pipes frames to ffmpeg (must be on PATH)";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        return Err(USAGE.into());
    }
    let at: f32 = match args.iter().position(|a| a == "--at") {
        Some(i) => args.get(i + 1).and_then(|v| v.parse().ok()).ok_or("--at needs a number")?,
        None => 0.0,
    };
    let src = std::fs::read_to_string(&args[0]).map_err(|e| format!("{}: {e}", args[0]))?;
    let p: Project = toml::from_str(&src).map_err(|e| format!("{}: {e}", args[0]))?;
    if p.scenes.is_empty() || p.scenes.iter().any(|s| s.duration <= 0.0) {
        return Err("need at least one [[scene]], each with duration > 0".into());
    }
    let (w, h, fps) = (p.video.width, p.video.height, p.video.fps.max(1));
    if w == 0 || h == 0 || w > 7680 || h > 4320 {
        return Err("video width/height must be 1..=7680 x 1..=4320".into());
    }
    let out = &args[1];
    let frames = (p.duration() * fps as f32).round().max(1.0) as u32;
    let frame_rgb = |i: u32| render(&p, i as f32 / fps as f32).rgb();
    let ext = out.rsplit('.').next().unwrap_or("").to_ascii_lowercase();

    match ext.as_str() {
        "png" => {
            let f = std::fs::File::create(out).map_err(|e| format!("{out}: {e}"))?;
            let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            let rgb = render(&p, at).rgb();
            enc.write_header().and_then(|mut wr| wr.write_image_data(&rgb)).map_err(|e| e.to_string())?;
        }
        "gif" => {
            if w > 65535 || h > 65535 {
                return Err("gif too large".into());
            }
            let f = std::fs::File::create(out).map_err(|e| format!("{out}: {e}"))?;
            let mut enc = gif::Encoder::new(f, w as u16, h as u16, &[]).map_err(|e| e.to_string())?;
            enc.set_repeat(gif::Repeat::Infinite).map_err(|e| e.to_string())?;
            for i in 0..frames {
                let mut fr = gif::Frame::from_rgb_speed(w as u16, h as u16, &frame_rgb(i), 10);
                fr.delay = (100.0 / fps as f32).round().max(2.0) as u16; // GIF delay is in 1/100 s
                enc.write_frame(&fr).map_err(|e| e.to_string())?;
            }
        }
        "mp4" => {
            let mut ff = Command::new("ffmpeg")
                .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s"])
                .arg(format!("{w}x{h}"))
                .args(["-r", &fps.to_string(), "-i", "-", "-pix_fmt", "yuv420p"])
                .arg(out)
                .stdin(Stdio::piped())
                .spawn()
                .map_err(|e| format!("could not start ffmpeg: {e}"))?;
            let mut stdin = ff.stdin.take().ok_or("no ffmpeg stdin")?;
            for i in 0..frames {
                stdin.write_all(&frame_rgb(i)).map_err(|e| format!("ffmpeg closed early: {e}"))?;
            }
            drop(stdin);
            if !ff.wait().map_err(|e| e.to_string())?.success() {
                return Err("ffmpeg failed (mp4 needs even width/height)".into());
            }
        }
        _ => return Err(format!("unknown output type '.{ext}'\n{USAGE}")),
    }
    eprintln!("wrote {out} ({frames} frames, {w}x{h} @ {fps}fps)");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
