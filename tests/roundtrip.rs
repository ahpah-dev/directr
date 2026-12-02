use directr::audio;
use directr::scene::{render, Project};
use directr::sfx::SFX_PACK;
use directr::styles::{build_template, ART_STYLES, TEMPLATES};

#[test]
fn project_survives_save_and_load() {
    let src = std::fs::read_to_string("examples/demo.toml").unwrap();
    let p: Project = toml::from_str(&src).unwrap();
    let out = toml::to_string_pretty(&p).expect("serialize");
    let q: Project = toml::from_str(&out).expect("reload");
    assert!(p == q);
}

#[test]
fn templates_roundtrip_and_render() {
    for tpl in TEMPLATES {
        let mut p = build_template(tpl.id);
        p.thumbnail = Some(directr::styles::build_thumbnail_preset("mystery"));
        let serialized = toml::to_string_pretty(&p).expect("serialize template");
        let reloaded: Project = toml::from_str(&serialized).expect("reload template");
        assert!(p == reloaded, "template {} roundtrip mismatch", tpl.id);

        // Render preview frame at low resolution to keep tests fast
        p.video.width = 320;
        p.video.height = 180;
        let cv = render(&p, 0.8);
        assert_eq!(cv.w, 320);
        assert_eq!(cv.h, 180);

        let mixed = audio::samples(&p).expect("mix audio");
        assert!(mixed.is_some(), "template {} should have SFX audio", tpl.id);
    }
}

#[test]
fn all_art_styles_and_sfx_work() {
    let mut p = build_template("casinoman");
    p.video.width = 240;
    p.video.height = 135;
    for st in ART_STYLES {
        p.video.style = st.id.into();
        let cv = render(&p, 1.2);
        assert_eq!(cv.px.len(), 240 * 135 * 4);
    }
    for s in SFX_PACK {
        let buf = directr::sfx::samples(s.id).expect("sfx samples");
        assert!(!buf.is_empty());
    }
}

#[test]
fn interactive_preview_frame_renders_under_budget() {
    let mut p = build_template("casinoman");
    p.video.width = 480;
    p.video.height = 270;
    // Warm font cache once
    let _ = render(&p, 1.2);
    let t0 = std::time::Instant::now();
    for i in 0..10 {
        let _ = render(&p, 0.5 + i as f32 * 0.1);
    }
    let avg_ms = t0.elapsed().as_secs_f64() * 1000.0 / 10.0;
    eprintln!("480x270 interactive render avg: {avg_ms:.2} ms/frame");
    assert!(avg_ms < 25.0, "render too slow: {avg_ms:.2} ms");
}
