mod app;
mod export_ui;
mod inspector;
mod library;
mod player;
mod preview;
mod script;
mod theme;
mod timeline;
mod timeline_tracks;
mod wave;

fn main() -> eframe::Result {
    let mut path = None;
    let mut shot = None;
    let mut state = String::new(); // test hook: "sel=1.0;tab=effects;export=1;t=4.0"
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
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1440.0, 880.0]).with_min_inner_size([1000.0, 640.0]).with_title("Directr Studio"),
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
                        st.tab = match v {
                            "media" => app::Tab::Media,
                            "sprites" => app::Tab::Sprites,
                            "shapes" => app::Tab::Shapes,
                            "effects" => app::Tab::Effects,
                            "script" => app::Tab::Script,
                            _ => app::Tab::Text,
                        }
                    }
                    ("export", _) => st.export.open = true,
                    ("t", v) => st.t = v.parse().unwrap_or(0.0),
                    _ => {}
                }
            }
            Ok(Box::new(st))
        }),
    )
}
