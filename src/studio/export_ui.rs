//! Export dialog: format, size, fps, destination, progress and cancel.
use crate::app::Studio;
use crate::theme::*;
use directr::export::{export, frame_count};
use eframe::egui::{self, Color32, RichText};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

const FORMATS: [(&str, &str, &str); 5] = [
    ("avi", "AVI video", "Built in (MJPEG + audio). Opens in VLC and most editors."),
    ("mp4", "MP4 video", "H.264 + AAC. Needs ffmpeg installed and on PATH."),
    ("gif", "GIF", "Looping animation, no audio."),
    ("png", "PNG sequence", "One image per frame."),
    ("wav", "Audio only", "The mixed soundtrack as WAV."),
];
const SIZES: [(&str, u32); 4] = [("720p", 720), ("1080p", 1080), ("2K", 1440), ("4K", 2160)];

struct Job {
    done: Arc<AtomicU32>,
    total: u32,
    cancel: Arc<AtomicBool>,
    result: Arc<Mutex<Option<Result<(), String>>>>,
    out: String,
}

pub struct ExportUi {
    pub open: bool,
    fmt: usize,
    size: usize, // index into SIZES, 4 = project size
    fps: usize,  // 0..3 = 24,30,60, 3 = project fps
    path: String,
    job: Option<Job>,
    msg: Option<(bool, String)>,
}

impl Default for ExportUi {
    fn default() -> Self {
        ExportUi { open: false, fmt: 0, size: 4, fps: 3, path: String::new(), job: None, msg: None }
    }
}

impl Studio {
    pub fn export_window(&mut self, ctx: &egui::Context) {
        if !self.export.open {
            return;
        }
        let mut open = true;
        egui::Window::new("Export").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).default_width(560.0).show(ctx, |ui| {
            let busy = self.export.job.is_some();
            ui.add_enabled_ui(!busy, |ui| {
                ui.label(RichText::new("FORMAT").small().strong().color(MUTED));
                for (k, (_, name, note)) in FORMATS.iter().enumerate() {
                    if ui.selectable_label(self.export.fmt == k, format!("{name}   —   {note}")).clicked() {
                        self.export.fmt = k;
                    }
                }
                ui.add_space(6.0);
                if FORMATS[self.export.fmt].0 != "wav" {
                    ui.label(RichText::new("RESOLUTION (keeps your aspect ratio)").small().strong().color(MUTED));
                    ui.horizontal(|ui| {
                        for (k, (n, _)) in SIZES.iter().enumerate() {
                            if chip(ui, n, self.export.size == k) {
                                self.export.size = k;
                            }
                        }
                        if chip(ui, &format!("Project ({}×{})", self.proj.video.width, self.proj.video.height), self.export.size == 4) {
                            self.export.size = 4;
                        }
                    });
                    ui.label(RichText::new("FRAME RATE").small().strong().color(MUTED));
                    ui.horizontal(|ui| {
                        for (k, f) in [24, 30, 60].iter().enumerate() {
                            if chip(ui, &format!("{f} fps"), self.export.fps == k) {
                                self.export.fps = k;
                            }
                        }
                        if chip(ui, &format!("Project ({})", self.proj.video.fps), self.export.fps == 3) {
                            self.export.fps = 3;
                        }
                    });
                    ui.add_space(4.0);
                    let mut mb = self.proj.video.motion_blur * 100.0;
                    if slider_reset(ui, "Motion blur", &mut mb, 0.0..=100.0, 0.0, "%", 0) {
                        self.proj.video.motion_blur = mb / 100.0;
                    }
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.export.path).desired_width(300.0).hint_text("Choose where to save…"));
                    if ui.button("Browse…").clicked() {
                        let (ext, name, _) = FORMATS[self.export.fmt];
                        let stem = self.path.as_ref().and_then(|p| p.file_stem()).map_or("video".to_string(), |s| s.to_string_lossy().into());
                        let dialog = rfd::FileDialog::new().set_file_name(if ext == "png" { format!("{stem}_%04d.png") } else { format!("{stem}.{ext}") }).add_filter(name, &[ext]);
                        if let Some(p) = dialog.save_file() {
                            self.export.path = p.to_string_lossy().into();
                        }
                    }
                });
            });
            ui.add_space(8.0);
            if let Some(job) = &self.export.job {
                let d = job.done.load(Ordering::Relaxed);
                ui.add(egui::ProgressBar::new(d as f32 / job.total.max(1) as f32).show_percentage().animate(true));
                if ui.button("Cancel").clicked() {
                    job.cancel.store(true, Ordering::Relaxed);
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                let finished = job.result.lock().ok().and_then(|mut r| r.take());
                if let Some(res) = finished {
                    let out = job.out.clone();
                    self.export.msg = Some(match res {
                        Ok(()) => (true, format!("Saved {out}")),
                        Err(e) if e == "cancelled" => (false, "Export cancelled".into()),
                        Err(e) => (false, e),
                    });
                    self.export.job = None;
                }
            } else {
                let can = !self.export.path.trim().is_empty();
                let b = egui::Button::new(RichText::new("Export").strong().color(Color32::BLACK)).fill(ACCENT).min_size(egui::vec2(120.0, 30.0));
                if ui.add_enabled(can, b).clicked() {
                    self.start_export();
                }
            }
            if let Some((ok, m)) = &self.export.msg {
                ui.add_space(6.0);
                ui.label(RichText::new(m).color(if *ok { ACCENT } else { Color32::from_rgb(255, 120, 120) }));
            }
        });
        self.export.open = open;
    }

    fn start_export(&mut self) {
        let mut p = self.proj.clone();
        if FORMATS[self.export.fmt].0 != "wav" {
            if let Some((_, short)) = SIZES.get(self.export.size) {
                // `short` is the shorter side; keep the project's aspect ratio
                let (w, h) = (p.video.width as f32, p.video.height as f32);
                let k = *short as f32 / w.min(h);
                p.video.width = ((w * k) / 2.0).round() as usize * 2;
                p.video.height = ((h * k) / 2.0).round() as usize * 2;
            }
            if let Some(f) = [24, 30, 60].get(self.export.fps) {
                p.video.fps = *f;
            }
        }
        let mut out = self.export.path.trim().to_string();
        let ext = FORMATS[self.export.fmt].0;
        if !out.to_lowercase().ends_with(&format!(".{ext}")) {
            out = format!("{}.{ext}", out.trim_end_matches('.'));
        }
        if ext == "png" && !out.contains("%04d") {
            out = out.replace(".png", "_%04d.png");
        }
        let (done, cancel, result) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
        let total = frame_count(&p);
        let (d2, c2, r2, out2) = (done.clone(), cancel.clone(), result.clone(), out.clone());
        std::thread::spawn(move || {
            let res = export(&p, &out2, 0.0, &|d, _| {
                d2.store(d, Ordering::Relaxed);
                !c2.load(Ordering::Relaxed)
            });
            *r2.lock().unwrap() = Some(res);
        });
        self.export.msg = None;
        self.export.job = Some(Job { done, total, cancel, result, out });
    }
}
