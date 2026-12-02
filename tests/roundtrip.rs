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
    assert!(lines[1].contains("pose_character"));
    assert!(lines[2].contains("Ember"));
    assert!(lines[3].contains("Added text layer"));

    let saved: Project = toml::from_str(&std::fs::read_to_string(&tmp).unwrap()).unwrap();
    assert_eq!(saved.video.style, "ember");
    assert!(saved.scenes[0].item.iter().any(|it| it.text == "AI [DIRECTED]"));
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn rig_ik_fk_pen_mask_sfx_and_motion_blur_render() {
    use directr::{
        rig::{eval_pose, pose_preset, solve_2bone_ik, solve_fk, RigKeyframe},
        scene::{render_export, Item, Scene},
        sfx,
    };

    // 1. Verify expanded 46-SFX studio library
    assert!(sfx::SFX_PACK.len() >= 45);
    for meta in sfx::SFX_PACK {
        let smp = sfx::samples(meta.id).expect("sfx samples exist");
        assert!(!smp.is_empty(), "empty samples for {}", meta.id);
    }

    // 2. Verify 2-bone IK/FK consistency
    let pose = pose_preset("wave");
    let sk = solve_fk(320.0, 480.0, 96.0, 1.0, 1.0, 1.0, 0.0, &pose);
    let target = (sk.r_shoulder.0 + 28.0, sk.r_shoulder.1 - 14.0);
    let (sh, el) = solve_2bone_ik(sk.r_shoulder, target, sk.upper_arm, sk.forearm, -1.0, 1.0, pose.torso_lean, 0.0);
    let mut posed = pose.clone();
    posed.r_shoulder = sh;
    posed.r_elbow = el;
    let sk2 = solve_fk(320.0, 480.0, 96.0, 1.0, 1.0, 1.0, 0.0, &posed);
    let err = (sk2.r_hand.0 - target.0).hypot(sk2.r_hand.1 - target.1);
    assert!(err < 1.5, "IK solver hand error too large: {err}");

    // 3. Verify rig keyframe interpolation + render with pen shape, polygon mask, word_lock & motion blur
    let mut p = directr::styles::build_template("casinoman");
    p.video.width = 640;
    p.video.height = 360;
    p.video.motion_blur = 0.5;
    let mut sc = Scene {
        duration: 3.0,
        camera: "whip_pan".into(),
        ..Scene::default()
    };
    sc.item.push(Item {
        kind: "character".into(),
        sprite: "executive".into(),
        at: [0.5, 0.85],
        size: 1.2,
        rig: pose_preset("idle"),
        rig_keys: vec![
            RigKeyframe { time: 0.0, pose: pose_preset("idle"), ease: "smooth".into() },
            RigKeyframe { time: 1.5, pose: pose_preset("cheer"), ease: "spring".into() },
        ],
        ..Item::default()
    });
    sc.item.push(Item {
        kind: "pen".into(),
        points: vec![[0.2, 0.2], [0.35, 0.2], [0.3, 0.45]],
        closed: true,
        color: "#fbbf24".into(),
        ..Item::default()
    });
    sc.item.push(Item {
        kind: "rect".into(),
        at: [0.7, 0.4],
        w: 0.25,
        h: 0.3,
        mask: vec![[0.58, 0.25], [0.82, 0.25], [0.75, 0.55]],
        color: "#dc2626".into(),
        ..Item::default()
    });
    sc.item.push(Item {
        kind: "text".into(),
        text: "Every single word locks cleanly".into(),
        at: [0.5, 0.88],
        word_lock: true,
        ..Item::default()
    });
    p.scenes = vec![sc];

    let mid_pose = eval_pose(&p.scenes[0].item[0].rig, &p.scenes[0].item[0].rig_keys, "none", 0.75);
    assert!(mid_pose.l_shoulder > 30.0, "expected interpolated shoulder raise, got {}", mid_pose.l_shoulder);

    let frame = render_export(&p, 0.8);
    assert_eq!(frame.px.len(), 640 * 360 * 4);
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
