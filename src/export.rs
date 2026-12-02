//! Shared exporters used by the CLI and the editor.
use crate::audio;
use crate::scene::{render_export, Project};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn write_png(path: &str, w: usize, h: usize, rgb: &[u8]) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().and_then(|mut wr| wr.write_image_data(rgb)).map_err(|e| e.to_string())
}

pub fn frame_count(p: &Project) -> u32 {
    (p.duration() * p.video.fps.max(1) as f32).round().max(1.0) as u32
}

/// Render frames in parallel batches; `sink` receives them in order.
/// `progress(done, total)` returns false to cancel.
fn frames<T: Send>(
    p: &Project,
    progress: &dyn Fn(u32, u32) -> bool,
    work: impl Fn(Vec<u8>) -> T + Sync,
    mut sink: impl FnMut(u32, T) -> Result<(), String>,
) -> Result<(), String> {
    let n = frame_count(p);
    let fps = p.video.fps.max(1) as f32;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as u32;
    let mut i = 0;
    while i < n {
        if !progress(i, n) {
            return Err("cancelled".into());
        }
        let end = (i + threads).min(n);
        let work = &work;
        let batch: Vec<T> = std::thread::scope(|s| {
            let hs: Vec<_> = (i..end).map(|f| s.spawn(move || work(render_export(p, f as f32 / fps).rgb()))).collect();
            hs.into_iter().map(|h| h.join().expect("render thread panicked")).collect()
        });
        for (k, rgb) in batch.into_iter().enumerate() {
            sink(i + k as u32, rgb)?;
        }
        i = end;
    }
    progress(n, n);
    Ok(())
}

/// Export by output extension: avi (MJPEG, built in), gif, mp4 (ffmpeg), png (frame at `at`, or a sequence if the name has %04d), wav.
pub fn export(p: &Project, out: &str, at: f32, progress: &dyn Fn(u32, u32) -> bool) -> Result<(), String> {
    let (w, h, fps) = (p.video.width, p.video.height, p.video.fps.max(1));
    if w == 0 || h == 0 || w > 7680 || h > 4320 {
        return Err("video width/height must be 1..=7680 x 1..=4320".into());
    }
    if p.scenes.is_empty() || p.scenes.iter().any(|s| s.duration <= 0.0) {
        return Err("need at least one scene, each with duration > 0".into());
    }
    let ext = out.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "wav" => {
            audio::mix(p, out)?.ok_or("project has no audio tracks")?;
        }
        "png" if out.contains("%04d") => frames(p, progress, |rgb| rgb, |i, rgb| {
            write_png(&out.replace("%04d", &format!("{:04}", i + 1)), w, h, &rgb)
        })?,
        "png" => write_png(out, w, h, &render_export(p, at).rgb())?,
        "gif" => {
            if w > 65535 || h > 65535 {
                return Err("gif too large".into());
            }
            let f = std::fs::File::create(out).map_err(|e| format!("{out}: {e}"))?;
            let mut enc = gif::Encoder::new(f, w as u16, h as u16, &[]).map_err(|e| e.to_string())?;
            enc.set_repeat(gif::Repeat::Infinite).map_err(|e| e.to_string())?;
            let delay = (100.0 / fps as f32).round().max(2.0) as u16; // GIF delay is in 1/100 s
            frames(p, progress, |rgb| rgb, |_, rgb| {
                let mut fr = gif::Frame::from_rgb_speed(w as u16, h as u16, &rgb, 10);
                fr.delay = delay;
                enc.write_frame(&fr).map_err(|e| e.to_string())
            })?;
        }
        "avi" => {
            let snd = audio::samples(p)?;
            let mut avi = crate::avi::Avi::create(out, w as u32, h as u32, fps, snd.as_ref().map(|_| audio::SAMPLE_RATE))?;
            let per = audio::SAMPLE_RATE as usize / fps as usize; // stereo frames per video frame (rounding drift is < 1 frame)
            let jpeg = |rgb: Vec<u8>| {
                let mut buf = vec![];
                let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 92).encode(&rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8);
                buf
            };
            frames(p, progress, jpeg, |i, jpg| {
                avi.video(&jpg)?;
                if let Some(s) = &snd {
                    let (a, b) = ((i as usize * per * 2).min(s.len()), ((i as usize + 1) * per * 2).min(s.len()));
                    avi.audio(&s[a..b])?;
                }
                Ok(())
            })?;
            avi.finish()?;
        }
        "mp4" => {
            let wav = format!("{out}.tmp.wav");
            let has_audio = audio::mix(p, &wav)?.is_some();
            let mut cmd = Command::new("ffmpeg");
            cmd.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s"])
                .arg(format!("{w}x{h}"))
                .args(["-r", &fps.to_string(), "-i", "-"]);
            if has_audio {
                cmd.args(["-i", &wav, "-c:a", "aac", "-shortest"]);
            }
            let spawned = cmd.args(["-pix_fmt", "yuv420p"]).arg(out).stdin(Stdio::piped()).spawn();
            let mut ff = match spawned {
                Ok(c) => c,
                Err(e) => {
                    let _ = std::fs::remove_file(&wav);
                    return Err(format!("could not start ffmpeg (is it on PATH?): {e}"));
                }
            };
            let mut stdin = ff.stdin.take().ok_or("no ffmpeg stdin")?;
            let res = frames(p, progress, |rgb| rgb, |_, rgb| stdin.write_all(&rgb).map_err(|e| format!("ffmpeg closed early: {e}")));
            drop(stdin);
            let ok = ff.wait().map_err(|e| e.to_string())?.success();
            let _ = std::fs::remove_file(&wav);
            res?;
            if !ok {
                return Err("ffmpeg failed (mp4 needs even width/height)".into());
            }
        }
        _ => return Err(format!("unknown output type '.{ext}' (use avi, mp4, gif, png, wav)")),
    }
    Ok(())
}
