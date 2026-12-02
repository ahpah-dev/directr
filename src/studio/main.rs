mod app;
mod customizer;
mod export_ui;
mod icons;
mod inspector;
mod library;
mod modes;
mod player;
mod preview;
mod recorder;
mod rig_ui;
mod script;
mod theme;
mod thumbnail;
mod timeline;
mod timeline_tracks;
mod tts_ui;
mod wave;

fn main() -> eframe::Result {
    let mut path = None;
    let mut shot = None;
    let mut state = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--screenshot" {
            shot = args.next();
        } else if a == "--state" {
            state = args.next().unwrap_or_default();
        } else {
            path = Some(a);
        }
    }
    let opts = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 880.0])
            .with_min_inner_size([1060.0, 660.0])
            .with_title("Directr Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "Directr Studio",
        opts,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            let mut st = app::Studio::new(path, shot);
            for kv in state.split(';').filter_map(|kv| kv.split_once('=')) {
                match kv {
                    ("sel", v) => {
                        let n: Vec<usize> = v.split('.').filter_map(|x| x.parse().ok()).collect();
                        st.sel = match n[..] {
                            [i] => app::Sel::Scene(i),
                            [i, j] => app::Sel::Item(i, j),
                            _ => app::Sel::None,
                        };
                    }
                    ("tab", v) => {
                        st.left_view = match v {
                            "style" => app::LeftView::Style,
                            "samples" => app::LeftView::Samples,
                            "people" => app::LeftView::People,
                            "objects" => app::LeftView::Objects,
                            "camera" => app::LeftView::Camera,
                            "light" => app::LeftView::Light,
                            "effects" => app::LeftView::Effects,
                            "voice" => app::LeftView::Voice,
                            _ => app::LeftView::Media,
                        };
                    }
                    ("mode", v) => {
                        st.mode = match v {
                            "script" => app::Mode::SoundAndScript,
                            "thumbnail" => app::Mode::Thumbnail,
                            "storyboard" => app::Mode::Storyboard,
                            "learn" => app::Mode::Learn,
                            _ => app::Mode::Scene,
                        };
                    }
                    ("export", _) => st.export.open = true,
                    ("ai", _) => st.ai_connect_open = true,
                    ("customizer", _) => st.open_customizer_for_selection(),
                    ("rig", _) => {
                        st.layer_tab = app::LayerTab::Rig;
                        st.show_rig_gizmos = true;
                    }
                    ("t", v) => st.t = v.parse().unwrap_or(0.0),
                    _ => {}
                }
            }
            Ok(Box::new(st))
        }),
    )
}
