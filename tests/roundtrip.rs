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

#[test]
fn live_ipc_bridge_roundtrips_project_edits() {
    let mut p = build_template("casinoman");
    let bridge = directr::ipc::LiveBridge::start(p.clone(), 0.5);
    if !bridge.listening {
        return; // port busy in parallel environment
    }
    let snap = directr::ipc::fetch_live().expect("fetch live snapshot");
    assert_eq!(snap.project.scenes.len(), p.scenes.len());

    p.video.style = "neon".into();
    directr::ipc::push_live(&p, Some(1.25), "Switch to neon").expect("push live edit");
    let pending = bridge.take_pending().expect("pending edit queued");
    assert_eq!(pending.project.video.style, "neon");
    assert_eq!(pending.seek, Some(1.25));
    assert_eq!(pending.note, "Switch to neon");
}

#[test]
fn mcp_stdio_edits_project_file() {
    let bin = env!("CARGO_BIN_EXE_directr");
    let tmp = std::env::temp_dir().join(format!("directr_mcp_test_{}.toml", std::process::id()));
    let _ = std::fs::remove_file(&tmp);

    let mut child = std::process::Command::new(bin)
        .env("DIRECTR_PORT", "43999")
        .args(["mcp", "--file"])
        .arg(&tmp)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("spawn directr mcp");

    {
        use std::io::Write;
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2024-11-05"}}}}"#).unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{{}}}}"#).unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"set_art_style","arguments":{{"style":"ember"}}}}}}"#).unwrap();
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"add_layer","arguments":{{"shot_index":0,"kind":"text","text":"AI [DIRECTED]","at":[0.5,0.25]}}}}}}"#).unwrap();
    }

    let out = child.wait_with_output().expect("wait mcp");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[1].contains("generate_from_script"));
    assert!(lines[1].contains("generate_voiceover"));
    assert!(lines[2].contains("Ember"));
    assert!(lines[3].contains("Added text layer"));

    let saved: Project = toml::from_str(&std::fs::read_to_string(&tmp).unwrap()).unwrap();
    assert_eq!(saved.video.style, "ember");
    assert!(saved.scenes[0].item.iter().any(|it| it.text == "AI [DIRECTED]"));
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn tts_module_metadata_runner_and_wav_duration() {
    use directr::tts;
    assert!(tts::VOICES.contains(&"nina"));
    assert!(tts::STYLES.contains(&"documentary"));
    assert!(tts::PACES.contains(&"slow"));

    let out_name = tts::make_output_wav_path("Hello World!").unwrap();
    assert!(out_name.to_string_lossy().ends_with(".wav"));
    assert!(out_name.to_string_lossy().contains("voice_hello_world"));

    let tmp_wav = std::env::temp_dir().join(format!("directr_tts_dur_{}.wav", std::process::id()));
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 24_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    {
        let mut w = hound::WavWriter::create(&tmp_wav, spec).unwrap();
        for _ in 0..36_000 {
            w.write_sample(0i16).unwrap();
        }
        w.finalize().unwrap();
    }
    let dur = tts::wav_duration(&tmp_wav).unwrap();
    assert!((dur - 1.5).abs() < 0.02, "expected ~1.5s got {dur}");
    let _ = std::fs::remove_file(&tmp_wav);
}
