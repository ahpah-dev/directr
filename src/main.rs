use directr::{export, scene::Project};

const USAGE: &str = "usage:\n  directr init <project.toml>          write a starter project\n  directr <project.toml> <out> [flags]\n  directr-studio [project.toml]       the visual editor\n\nout: .gif | .mp4 (needs ffmpeg) | .png (one frame, or a sequence if the name has %04d) | .wav (audio mix only)\nflags: --at SECONDS (png frame)  --size WxH  --fps N";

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
