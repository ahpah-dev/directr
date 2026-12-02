//! Standard Model Context Protocol (MCP) stdio server for Directr (`directr mcp`).
use crate::export;
use crate::ipc;
use crate::rig::{pose_preset, RigKeyframe};
use crate::scene::{Audio, Bg, Item, Project, Scene};
use crate::sfx;
use crate::styles::{build_template, build_thumbnail_preset, light_preset, style_by_id, ART_STYLES, CAMERA_PRESETS, LIGHT_PRESETS};
use crate::tts;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

pub fn serve(file: Option<PathBuf>) -> Result<(), String> {
    let fallback_path = file.unwrap_or_else(|| PathBuf::from("project.toml"));
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("parse error: {e}") } });
                writeln!(stdout, "{err}").map_err(|e| e.to_string())?;
                stdout.flush().map_err(|e| e.to_string())?;
                continue;
            }
        };

        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(Value::Null);

        // Notifications have no id and expect no reply
        if id.is_none() {
            continue;
        }

        let resp = match method {
            "initialize" => {
                let proto = params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or("2024-11-05");
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocolVersion": proto,
                        "capabilities": { "tools": {} },
                        "serverInfo": { "name": "directr", "version": env!("CARGO_PKG_VERSION") },
                        "instructions": "You are connected to Directr Studio. Call `get_project` first to inspect the active video scenes, layers, lighting, cameras, and audio. Edits apply live in Directr Studio when open, or to the target TOML file headlessly."
                    }
                })
            }
            "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
            "tools/list" => json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": tool_defs() } }),
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let result = match call_tool(name, &args, &fallback_path) {
                    Ok(text) => json!({ "content": [{ "type": "text", "text": text }] }),
                    Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
                };
                json!({ "jsonrpc": "2.0", "id": id, "result": result })
            }
            _ => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("unknown method: {method}") } }),
        };

        writeln!(stdout, "{resp}").map_err(|e| e.to_string())?;
        stdout.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn load_project(fallback: &PathBuf) -> Result<(Project, f32, bool), String> {
    if let Some(snap) = ipc::fetch_live() {
        return Ok((snap.project, snap.t, true));
    }
    if fallback.exists() {
        let src = std::fs::read_to_string(fallback).map_err(|e| format!("{}: {e}", fallback.display()))?;
        let p: Project = toml::from_str(&src).map_err(|e| format!("{}: {e}", fallback.display()))?;
        return Ok((p, 0.0, false));
    }
    Ok((build_template("casinoman"), 0.0, false))
}

fn save_project(proj: &Project, seek: Option<f32>, note: &str, live: bool, fallback: &PathBuf) -> Result<String, String> {
    if live {
        ipc::push_live(proj, seek, note)?;
        return Ok(format!("{note} (applied live in Directr Studio)"));
    }
    let toml_s = toml::to_string_pretty(proj).map_err(|e| e.to_string())?;
    std::fs::write(fallback, toml_s).map_err(|e| format!("{}: {e}", fallback.display()))?;
    Ok(format!("{note} (saved to {})", fallback.display()))
}

fn call_tool(name: &str, args: &Value, fallback: &PathBuf) -> Result<String, String> {
    let (mut proj, t, live) = load_project(fallback)?;
    match name {
        "get_project" => {
            let styles: Vec<_> = ART_STYLES.iter().map(|s| s.id).collect();
            let cams: Vec<_> = CAMERA_PRESETS.iter().map(|c| c.id).collect();
            let lights: Vec<_> = LIGHT_PRESETS.iter().map(|l| l.id).collect();
            let sfxs: Vec<_> = sfx::SFX_PACK.iter().map(|s| s.id).collect();
            let out = json!({
                "live_studio_connected": live,
                "playhead_seconds": t,
                "total_duration": proj.duration(),
                "project": proj,
                "available_styles": styles,
                "available_cameras": cams,
                "available_lights": lights,
                "available_sfx": sfxs
            });
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())
        }
        "set_art_style" => {
            let style_id = args.get("style").and_then(|v| v.as_str()).unwrap_or("documentary");
            let st = style_by_id(style_id);
            proj.video.style = st.id.into();
            if let Some(w) = args.get("width").and_then(|v| v.as_u64()) {
                proj.video.width = w as usize;
            }
            if let Some(h) = args.get("height").and_then(|v| v.as_u64()) {
                proj.video.height = h as usize;
            }
            if let Some(fps) = args.get("fps").and_then(|v| v.as_u64()) {
                proj.video.fps = fps as u32;
            }
            if args.get("apply_to_shots").and_then(|v| v.as_bool()).unwrap_or(true) {
                let lp = light_preset(st.default_light);
                for sc in &mut proj.scenes {
                    sc.bg = Some(Bg::Two([st.bg_top.into(), st.bg_bot.into()]));
                    sc.ground = st.ground;
                    sc.ground_color = st.ground_col.into();
                    sc.light = lp.id.into();
                    sc.light_pos = lp.pos;
                    sc.light_color = lp.color.into();
                    sc.light_intensity = lp.intensity;
                    sc.light_ambient = lp.ambient;
                    sc.light_radius = lp.radius;
                    sc.light_pattern = lp.pattern.into();
                }
            }
            save_project(&proj, None, &format!("Set style to {}", st.name), live, fallback)
        }
        "add_shot" => {
            let st = style_by_id(&proj.video.style);
            let light_id = args.get("light").and_then(|v| v.as_str()).unwrap_or(st.default_light);
            let lp = light_preset(light_id);
            let sc = Scene {
                duration: args.get("duration").and_then(|v| v.as_f64()).unwrap_or(3.5) as f32,
                script_line: args.get("script_line").and_then(|v| v.as_str()).unwrap_or("").into(),
                bg: Some(Bg::Two([st.bg_top.into(), st.bg_bot.into()])),
                ground: st.ground,
                ground_color: st.ground_col.into(),
                light: lp.id.into(),
                light_pos: lp.pos,
                light_color: lp.color.into(),
                light_intensity: lp.intensity,
                light_ambient: lp.ambient,
                light_radius: lp.radius,
                light_pattern: lp.pattern.into(),
                camera: args.get("camera").and_then(|v| v.as_str()).unwrap_or("slow_push").into(),
                transition: args.get("transition").and_then(|v| v.as_str()).unwrap_or("crossfade").into(),
                ..Scene::default()
            };
            let idx = args.get("at_index").and_then(|v| v.as_u64()).map(|i| (i as usize).min(proj.scenes.len())).unwrap_or(proj.scenes.len());
            let seek_t: f32 = proj.scenes.iter().take(idx).map(|s| s.duration).sum();
            proj.scenes.insert(idx, sc);
            save_project(&proj, Some(seek_t + 0.1), &format!("Added shot {}", idx + 1), live, fallback)
        }
        "update_shot" => {
            let idx = args.get("shot_index").and_then(|v| v.as_u64()).ok_or("missing shot_index")? as usize;
            let sc = proj.scenes.get_mut(idx).ok_or("shot_index out of range")?;
            if let Some(d) = args.get("duration").and_then(|v| v.as_f64()) {
                sc.duration = (d as f32).max(0.2);
            }
            if let Some(c) = args.get("camera").and_then(|v| v.as_str()) {
                sc.camera = c.into();
                sc.keyframes.clear();
            }
            if let Some(a) = args.get("camera_amount").and_then(|v| v.as_f64()) {
                sc.camera_amount = (a as f32).clamp(0.0, 1.0);
            }
            if let Some(r) = args.get("camera_rotation").and_then(|v| v.as_f64()) {
                sc.camera_rotation = r as f32;
            }
            if let Some(l) = args.get("light").and_then(|v| v.as_str()) {
                let lp = light_preset(l);
                sc.light = lp.id.into();
                sc.light_pos = lp.pos;
                sc.light_color = lp.color.into();
                sc.light_intensity = lp.intensity;
                sc.light_ambient = lp.ambient;
                sc.light_radius = lp.radius;
                sc.light_pattern = lp.pattern.into();
            }
            if let Some(pos) = args.get("light_pos").and_then(|v| v.as_array()) {
                if pos.len() == 2 {
                    sc.light_pos = [pos[0].as_f64().unwrap_or(0.5) as f32, pos[1].as_f64().unwrap_or(0.3) as f32];
                }
            }
            if let Some(lc) = args.get("light_color").and_then(|v| v.as_str()) {
                sc.light_color = lc.into();
            }
            if let Some(li) = args.get("light_intensity").and_then(|v| v.as_f64()) {
                sc.light_intensity = li as f32;
            }
            if let Some(la) = args.get("light_ambient").and_then(|v| v.as_f64()) {
                sc.light_ambient = la as f32;
            }
            if let Some(tr) = args.get("transition").and_then(|v| v.as_str()) {
                sc.transition = tr.into();
            }
            if let Some(sl) = args.get("script_line").and_then(|v| v.as_str()) {
                sc.script_line = sl.into();
            }
            save_project(&proj, None, &format!("Updated shot {}", idx + 1), live, fallback)
        }
        "delete_shot" => {
            if proj.scenes.len() <= 1 {
                return Err("cannot delete the only remaining shot".into());
            }
            let idx = args.get("shot_index").and_then(|v| v.as_u64()).ok_or("missing shot_index")? as usize;
            if idx >= proj.scenes.len() {
                return Err("shot_index out of range".into());
            }
            proj.scenes.remove(idx);
            save_project(&proj, Some(0.0), &format!("Deleted shot {}", idx + 1), live, fallback)
        }
        "add_layer" => {
            let idx = args.get("shot_index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let sc = proj.scenes.get_mut(idx).ok_or("shot_index out of range")?;
            let mut it = Item::default();
            it.kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("text").into();
            apply_item_args(&mut it, args);
            sc.item.push(it);
            let li = sc.item.len() - 1;
            let seek_t: f32 = proj.scenes.iter().take(idx).map(|s| s.duration).sum();
            save_project(&proj, Some(seek_t + proj.scenes[idx].item[li].start + 0.1), &format!("Added {} layer to shot {}", proj.scenes[idx].item[li].kind, idx + 1), live, fallback)
        }
        "update_layer" => {
            let si = args.get("shot_index").and_then(|v| v.as_u64()).ok_or("missing shot_index")? as usize;
            let li = args.get("layer_index").and_then(|v| v.as_u64()).ok_or("missing layer_index")? as usize;
            let it = proj.scenes.get_mut(si).and_then(|s| s.item.get_mut(li)).ok_or("layer out of range")?;
            apply_item_args(it, args);
            save_project(&proj, None, &format!("Updated layer {} in shot {}", li + 1, si + 1), live, fallback)
        }
        "delete_layer" => {
            let si = args.get("shot_index").and_then(|v| v.as_u64()).ok_or("missing shot_index")? as usize;
            let li = args.get("layer_index").and_then(|v| v.as_u64()).ok_or("missing layer_index")? as usize;
            let sc = proj.scenes.get_mut(si).ok_or("shot_index out of range")?;
            if li >= sc.item.len() {
                return Err("layer_index out of range".into());
            }
            sc.item.remove(li);
            save_project(&proj, None, &format!("Removed layer {} from shot {}", li + 1, si + 1), live, fallback)
        }
        "add_sfx" => {
            let sfx_id = args.get("sfx").and_then(|v| v.as_str()).unwrap_or("whoosh");
            let meta = sfx::meta(sfx_id).ok_or_else(|| format!("unknown sfx '{sfx_id}'"))?;
            let start = args.get("start").and_then(|v| v.as_f64()).unwrap_or(t as f64) as f32;
            let vol = args.get("volume").and_then(|v| v.as_f64()).unwrap_or(0.8) as f32;
            proj.audio.push(Audio {
                lane: "sfx".into(),
                sfx: meta.id.into(),
                label: format!("AI: {}", meta.name),
                start: start.max(0.0),
                volume: vol.clamp(0.0, 1.5),
                ..Audio::default()
            });
            save_project(&proj, None, &format!("Added SFX '{}' at {:.2}s", meta.name, start), live, fallback)
        }
        "generate_from_script" => {
            let script = args.get("script").and_then(|v| v.as_str()).ok_or("missing script")?;
            let mood = args.get("mood").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let speed = args.get("speed").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
            let vertical = args.get("vertical").and_then(|v| v.as_bool()).unwrap_or(false);
            if vertical {
                proj.video.width = 1080;
                proj.video.height = 1920;
            }
            let st_style = style_by_id(&proj.video.style);
            let lines: Vec<String> = script
                .split(['.', '!', '?', '\n'])
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if lines.is_empty() {
                return Err("script had no sentences".into());
            }
            let wps = [2.0f32, 2.5, 3.2][speed.min(2)];
            let cams = ["slow_push", "pull_out", "pan_left", "crash_zoom"];
            let mut scenes = Vec::new();
            let mut off = 0.0f32;
            proj.audio.retain(|a| a.lane != "sfx");
            for (i, line) in lines.iter().enumerate() {
                let words = line.split_whitespace().count() as f32;
                let dur = (words / wps + 0.35).max(1.8);
                let lp = light_preset(st_style.default_light);
                let mut items = vec![];
                if i % 2 == 0 {
                    items.push(Item {
                        kind: "character".into(),
                        sprite: if mood == 3 { "detective" } else { "executive" }.into(),
                        at: [0.5, 0.84],
                        size: 1.25,
                        color: "#1e293b".into(),
                        anim: "pop_in".into(),
                        action: "head_tilt".into(),
                        shadow: true,
                        catch_light: true,
                        ..Item::default()
                    });
                }
                items.push(Item {
                    kind: "text".into(),
                    text: line.clone(),
                    at: [0.5, 0.86],
                    size: 4.8,
                    font: "sans".into(),
                    color: st_style.text_col.into(),
                    highlight_color: st_style.highlight_bg.into(),
                    highlight_text: st_style.highlight_fg.into(),
                    anim: "fade_in".into(),
                    dur: 0.35,
                    shadow: true,
                    ..Item::default()
                });
                scenes.push(Scene {
                    duration: dur,
                    script_line: line.clone(),
                    bg: Some(Bg::Two([st_style.bg_top.into(), st_style.bg_bot.into()])),
                    ground: st_style.ground,
                    ground_color: st_style.ground_col.into(),
                    light: lp.id.into(),
                    light_pos: lp.pos,
                    light_color: lp.color.into(),
                    light_intensity: lp.intensity,
                    light_ambient: lp.ambient,
                    light_radius: lp.radius,
                    light_pattern: lp.pattern.into(),
                    camera: cams[i % cams.len()].into(),
                    transition: if i == 0 { "fade" } else { "crossfade" }.into(),
                    item: items,
                    ..Scene::default()
                });
                if i > 0 {
                    proj.audio.push(Audio {
                        lane: "sfx".into(),
                        sfx: "soft_whoosh".into(),
                        label: format!("Shot {} whoosh", i + 1),
                        start: (off - 0.15).max(0.0),
                        volume: 0.65,
                        ..Audio::default()
                    });
                }
                off += dur;
            }
            if args.get("replace").and_then(|v| v.as_bool()).unwrap_or(true) {
                proj.scenes = scenes;
            } else {
                proj.scenes.extend(scenes);
            }
            save_project(&proj, Some(0.1), &format!("Generated {} directed shots from script", proj.scenes.len()), live, fallback)
        }
        "set_thumbnail" => {
            let preset = args.get("preset").and_then(|v| v.as_str()).unwrap_or("mystery");
            let mut thumb = build_thumbnail_preset(preset);
            if let Some(hl) = args.get("headline").and_then(|v| v.as_str()) {
                if let Some(txt) = thumb.item.iter_mut().find(|it| it.kind == "text") {
                    txt.text = hl.into();
                }
            }
            proj.thumbnail = Some(thumb.clone());
            if let Some(out) = args.get("export_png_path").and_then(|v| v.as_str()) {
                let mut tp = proj.clone();
                tp.video.width = 1280;
                tp.video.height = 720;
                tp.scenes = vec![thumb];
                export::export(&tp, out, 0.5, &|_, _| true)?;
            }
            save_project(&proj, None, &format!("Updated thumbnail ({preset})"), live, fallback)
        }
        "generate_voiceover" => {
            let text = args.get("text").and_then(|v| v.as_str()).ok_or("missing text")?;
            let voice = args.get("voice").and_then(|v| v.as_str()).unwrap_or("nina");
            let style = args.get("style").and_then(|v| v.as_str()).unwrap_or("documentary");
            let pace = args.get("pace").and_then(|v| v.as_str()).unwrap_or("normal");
            let vol = args.get("volume").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            let auto_install = args.get("auto_install").and_then(|v| v.as_bool()).unwrap_or(true);
            let fit_shot = args.get("fit_shot").and_then(|v| v.as_bool()).unwrap_or(true);
            let out_path = if let Some(p) = args.get("out_path").and_then(|v| v.as_str()) {
                PathBuf::from(p)
            } else {
                tts::make_output_wav_path(text)?
            };
            let res = tts::synthesize_to_wav(
                text,
                &out_path,
                voice,
                style,
                pace,
                auto_install,
                |_| {},
            )?;
            let start = if let Some(s) = args.get("start").and_then(|v| v.as_f64()) {
                s as f32
            } else if let Some(si) = args.get("shot_index").and_then(|v| v.as_u64()) {
                let si = si as usize;
                let off: f32 = proj.scenes.iter().take(si).map(|s| s.duration).sum();
                if fit_shot {
                    if let Some(sc) = proj.scenes.get_mut(si) {
                        sc.duration = sc.duration.max(res.duration_secs + 0.25);
                    }
                }
                off
            } else {
                t
            };
            let short_label: String = text.chars().take(28).collect();
            proj.audio.push(Audio {
                file: res.path.to_string_lossy().into(),
                lane: "voice".into(),
                label: format!("TTS ({voice}): {short_label}"),
                start: start.max(0.0),
                volume: vol.clamp(0.0, 1.5),
                ..Audio::default()
            });
            save_project(
                &proj,
                Some(start.max(0.0)),
                &format!("Generated Libra-TTS ({voice}/{style}, {:.2}s) -> {}", res.duration_secs, res.path.display()),
                live,
                fallback,
            )
        }
        "pose_character" => {
            let si = args.get("shot_index").and_then(|v| v.as_u64()).ok_or("missing shot_index")? as usize;
            let li = args.get("layer_index").and_then(|v| v.as_u64()).ok_or("missing layer_index")? as usize;
            let it = proj.scenes.get_mut(si).and_then(|s| s.item.get_mut(li)).ok_or("layer out of range")?;
            if let Some(preset) = args.get("preset").and_then(|v| v.as_str()) {
                let ls = it.rig.lip_sync;
                it.rig = pose_preset(preset);
                it.rig.lip_sync = ls;
            }
            if let Some(v) = args.get("expression").and_then(|v| v.as_str()) {
                it.rig.expression = v.into();
            }
            if let Some(v) = args.get("lip_sync").and_then(|v| v.as_bool()) {
                it.rig.lip_sync = v;
            }
            if let Some(v) = args.get("torso_lean").and_then(|v| v.as_f64()) { it.rig.torso_lean = v as f32; }
            if let Some(v) = args.get("head_rot").and_then(|v| v.as_f64()) { it.rig.head_rot = v as f32; }
            if let Some(v) = args.get("l_shoulder").and_then(|v| v.as_f64()) { it.rig.l_shoulder = v as f32; }
            if let Some(v) = args.get("l_elbow").and_then(|v| v.as_f64()) { it.rig.l_elbow = v as f32; }
            if let Some(v) = args.get("r_shoulder").and_then(|v| v.as_f64()) { it.rig.r_shoulder = v as f32; }
            if let Some(v) = args.get("r_elbow").and_then(|v| v.as_f64()) { it.rig.r_elbow = v as f32; }
            if let Some(v) = args.get("l_hip").and_then(|v| v.as_f64()) { it.rig.l_hip = v as f32; }
            if let Some(v) = args.get("l_knee").and_then(|v| v.as_f64()) { it.rig.l_knee = v as f32; }
            if let Some(v) = args.get("r_hip").and_then(|v| v.as_f64()) { it.rig.r_hip = v as f32; }
            if let Some(v) = args.get("r_knee").and_then(|v| v.as_f64()) { it.rig.r_knee = v as f32; }
            if let Some(kt) = args.get("keyframe_time").and_then(|v| v.as_f64()) {
                let ease = args.get("ease").and_then(|v| v.as_str()).unwrap_or("spring").to_string();
                let kf_t = kt as f32;
                let pose = it.rig.clone();
                it.rig_keys.retain(|k| (k.time - kf_t).abs() > 0.05);
                it.rig_keys.push(RigKeyframe { time: kf_t, pose, ease });
                it.rig_keys.sort_by(|a, b| a.time.total_cmp(&b.time));
            }
            save_project(&proj, None, &format!("Posed character rig in shot {} layer {}", si + 1, li + 1), live, fallback)
        }
        "seek_and_export" => {
            let seek_t = args.get("seek").and_then(|v| v.as_f64()).map(|v| v as f32);
            if let Some(st) = seek_t {
                if live {
                    ipc::push_live(&proj, Some(st), &format!("Seeked to {st:.2}s"))?;
                }
            }
            if let Some(out) = args.get("export_path").and_then(|v| v.as_str()) {
                let at = args.get("at").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                export::export(&proj, out, at, &|_, _| true)?;
                return Ok(format!("Exported to {out}"));
            }
            Ok(format!("Seeked to {:.2}s", seek_t.unwrap_or(t)))
        }
        _ => Err(format!("unknown tool: {name}")),
    }
}

fn apply_item_args(it: &mut Item, args: &Value) {
    if let Some(v) = args.get("text").and_then(|v| v.as_str()) {
        it.text = v.into();
    }
    if let Some(v) = args.get("sprite").and_then(|v| v.as_str()) {
        it.sprite = v.into();
    }
    if let Some(v) = args.get("file").and_then(|v| v.as_str()) {
        it.file = v.into();
    }
    if let Some(a) = args.get("at").and_then(|v| v.as_array()) {
        if a.len() == 2 {
            it.at = [a[0].as_f64().unwrap_or(0.5) as f32, a[1].as_f64().unwrap_or(0.5) as f32];
        }
    }
    if let Some(a) = args.get("to").and_then(|v| v.as_array()) {
        if a.len() == 2 {
            it.to = Some([a[0].as_f64().unwrap_or(0.5) as f32, a[1].as_f64().unwrap_or(0.5) as f32]);
        }
    }
    if let Some(v) = args.get("size").and_then(|v| v.as_f64()) {
        it.size = v as f32;
    }
    if let Some(v) = args.get("w").and_then(|v| v.as_f64()) {
        it.w = v as f32;
    }
    if let Some(v) = args.get("h").and_then(|v| v.as_f64()) {
        it.h = v as f32;
    }
    if let Some(v) = args.get("r").and_then(|v| v.as_f64()) {
        it.r = v as f32;
    }
    if let Some(v) = args.get("rotation").and_then(|v| v.as_f64()) {
        it.rotation = v as f32;
    }
    if let Some(v) = args.get("color").and_then(|v| v.as_str()) {
        it.color = v.into();
    }
    if let Some(v) = args.get("highlight_color").and_then(|v| v.as_str()) {
        it.highlight_color = v.into();
    }
    if let Some(v) = args.get("font").and_then(|v| v.as_str()) {
        it.font = v.into();
    }
    if let Some(v) = args.get("frame_style").and_then(|v| v.as_str()) {
        it.frame_style = v.into();
    }
    if let Some(v) = args.get("anim").and_then(|v| v.as_str()) {
        it.anim = v.into();
    }
    if let Some(v) = args.get("action").and_then(|v| v.as_str()) {
        it.action = v.into();
    }
    if let Some(v) = args.get("start").and_then(|v| v.as_f64()) {
        it.start = v as f32;
    }
    if let Some(v) = args.get("end").and_then(|v| v.as_f64()) {
        it.end = Some(v as f32);
    }
    if let Some(v) = args.get("mirror").and_then(|v| v.as_bool()) {
        it.mirror = v;
    }
    if let Some(v) = args.get("shadow").and_then(|v| v.as_bool()) {
        it.shadow = v;
    }
    if let Some(v) = args.get("catch_light").and_then(|v| v.as_bool()) {
        it.catch_light = v;
    }
    if let Some(v) = args.get("opacity").and_then(|v| v.as_f64()) {
        it.opacity = (v as f32).clamp(0.0, 1.0);
    }
    if let Some(v) = args.get("word_lock").and_then(|v| v.as_bool()) {
        it.word_lock = v;
    }
    if let Some(v) = args.get("blend").and_then(|v| v.as_str()) {
        it.blend = v.into();
    }
}

fn tool_defs() -> Value {
    json!([
        {
            "name": "get_project",
            "description": "Inspect the current Directr video project (shots, layers, camera, lighting, audio/SFX, thumbnail, and available style/camera/light/sfx presets).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "set_art_style",
            "description": "Change the global Art Style world (documentary, paper, doll, shadow, chalk, neon, ember, pixel, toon, voxel, dino_city, blank) and video resolution/fps.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "style": { "type": "string" },
                    "width": { "type": "integer" },
                    "height": { "type": "integer" },
                    "fps": { "type": "integer" },
                    "apply_to_shots": { "type": "boolean" }
                },
                "required": ["style"]
            }
        },
        {
            "name": "add_shot",
            "description": "Add a new directed shot with duration, camera move, lighting preset, script line, and transition.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "duration": { "type": "number" },
                    "camera": { "type": "string" },
                    "light": { "type": "string" },
                    "script_line": { "type": "string" },
                    "transition": { "type": "string" },
                    "at_index": { "type": "integer" }
                }
            }
        },
        {
            "name": "update_shot",
            "description": "Edit a shot's duration, camera move, camera strength/roll, lighting preset, draggable light_pos [x,y], light_color, intensity, ambient, or transition.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "shot_index": { "type": "integer" },
                    "duration": { "type": "number" },
                    "camera": { "type": "string" },
                    "camera_amount": { "type": "number" },
                    "camera_rotation": { "type": "number" },
                    "light": { "type": "string" },
                    "light_pos": { "type": "array", "items": { "type": "number" } },
                    "light_color": { "type": "string" },
                    "light_intensity": { "type": "number" },
                    "light_ambient": { "type": "number" },
                    "transition": { "type": "string" },
                    "script_line": { "type": "string" }
                },
                "required": ["shot_index"]
            }
        },
        {
            "name": "delete_shot",
            "description": "Remove a shot by 0-based index (at least 1 shot must remain).",
            "inputSchema": {
                "type": "object",
                "properties": { "shot_index": { "type": "integer" } },
                "required": ["shot_index"]
            }
        },
        {
            "name": "add_layer",
            "description": "Add a visual layer to a shot: text (use [word] for highlight pill), character (executive, detective, presenter, silhouette, dino_director), rect (frame_style: polaroid/taped/rounded), image, pie_chart, bar_chart, magnifying_glass, arrow, line, circle, or sprite.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "shot_index": { "type": "integer" },
                    "kind": { "type": "string" },
                    "text": { "type": "string" },
                    "sprite": { "type": "string" },
                    "file": { "type": "string" },
                    "at": { "type": "array", "items": { "type": "number" } },
                    "to": { "type": "array", "items": { "type": "number" } },
                    "size": { "type": "number" },
                    "w": { "type": "number" },
                    "h": { "type": "number" },
                    "r": { "type": "number" },
                    "rotation": { "type": "number" },
                    "color": { "type": "string" },
                    "highlight_color": { "type": "string" },
                    "font": { "type": "string" },
                    "frame_style": { "type": "string" },
                    "anim": { "type": "string" },
                    "action": { "type": "string" },
                    "start": { "type": "number" },
                    "end": { "type": "number" },
                    "shadow": { "type": "boolean" },
                    "catch_light": { "type": "boolean" },
                    "mirror": { "type": "boolean" }
                },
                "required": ["shot_index", "kind"]
            }
        },
        {
            "name": "update_layer",
            "description": "Modify any property of an existing layer in a shot.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "shot_index": { "type": "integer" },
                    "layer_index": { "type": "integer" },
                    "text": { "type": "string" },
                    "at": { "type": "array", "items": { "type": "number" } },
                    "to": { "type": "array", "items": { "type": "number" } },
                    "size": { "type": "number" },
                    "rotation": { "type": "number" },
                    "color": { "type": "string" },
                    "highlight_color": { "type": "string" },
                    "anim": { "type": "string" },
                    "action": { "type": "string" },
                    "start": { "type": "number" },
                    "end": { "type": "number" },
                    "mirror": { "type": "boolean" },
                    "shadow": { "type": "boolean" },
                    "catch_light": { "type": "boolean" },
                    "opacity": { "type": "number" }
                },
                "required": ["shot_index", "layer_index"]
            }
        },
        {
            "name": "delete_layer",
            "description": "Delete a layer from a shot by shot_index and layer_index.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "shot_index": { "type": "integer" },
                    "layer_index": { "type": "integer" }
                },
                "required": ["shot_index", "layer_index"]
            }
        },
        {
            "name": "add_sfx",
            "description": "Place any of 46 built-in studio SFX (whoosh, soft_whoosh, whip, zoom_swoosh, riser, pop, thud, boom, sub_drop, slam, shutter, click, type_key, chime, ding, paper, chalk, footstep, cloth_swish, vinyl_crackle, mystery_sting, reveal_chord, glitch, etc.) at a timestamp.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sfx": { "type": "string" },
                    "start": { "type": "number" },
                    "volume": { "type": "number" }
                },
                "required": ["sfx"]
            }
        },
        {
            "name": "generate_from_script",
            "description": "Turn a narration script into timed, directed shots with characters, captions, camera moves, lighting, and Auto-SFX.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "script": { "type": "string" },
                    "mood": { "type": "integer", "description": "0=Documentary, 1=Explainer, 2=Fast, 3=Dark Mystery" },
                    "speed": { "type": "integer", "description": "0=Slow, 1=Normal, 2=Fast" },
                    "vertical": { "type": "boolean" },
                    "replace": { "type": "boolean" }
                },
                "required": ["script"]
            }
        },
        {
            "name": "set_thumbnail",
            "description": "Configure the project's 16:9 YouTube thumbnail from a preset (mystery, shock, data, split), optionally set its headline and export a PNG.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "preset": { "type": "string" },
                    "headline": { "type": "string" },
                    "export_png_path": { "type": "string" }
                }
            }
        },
        {
            "name": "generate_voiceover",
            "description": "Synthesize speech using Ekam/Libra-TTS (auto-installing Libra-TTS if needed) and add the generated WAV onto the timeline voice track.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": { "type": "string" },
                    "voice": { "type": "string", "description": "nina, sofia, aliya, maya, omar, jon, bob, or sam" },
                    "style": { "type": "string", "description": "documentary, warm, cheerful, excited, sad, frightened, calm, serious, wry, tender, whispering, or dramatic" },
                    "pace": { "type": "string", "description": "normal, slow, or fast" },
                    "start": { "type": "number", "description": "Timeline timestamp in seconds (defaults to playhead or shot_index start)" },
                    "shot_index": { "type": "integer", "description": "Optional 0-based shot index to align voiceover with" },
                    "fit_shot": { "type": "boolean", "description": "Expand shot_index duration to fit generated speech (default true)" },
                    "volume": { "type": "number" },
                    "auto_install": { "type": "boolean" },
                    "out_path": { "type": "string" }
                },
                "required": ["text"]
            }
        },
        {
            "name": "pose_character",
            "description": "Pose a rigged 2D character layer via pose presets (idle, wave, point, thinking, present, cheer, shocked, crossed, run_stride, jump, sit), facial expression, lip_sync toggle, bone joint angles, or rig keyframes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "shot_index": { "type": "integer" },
                    "layer_index": { "type": "integer" },
                    "preset": { "type": "string" },
                    "expression": { "type": "string" },
                    "lip_sync": { "type": "boolean" },
                    "torso_lean": { "type": "number" },
                    "head_rot": { "type": "number" },
                    "l_shoulder": { "type": "number" },
                    "l_elbow": { "type": "number" },
                    "r_shoulder": { "type": "number" },
                    "r_elbow": { "type": "number" },
                    "l_hip": { "type": "number" },
                    "l_knee": { "type": "number" },
                    "r_hip": { "type": "number" },
                    "r_knee": { "type": "number" },
                    "keyframe_time": { "type": "number" },
                    "ease": { "type": "string" }
                },
                "required": ["shot_index", "layer_index"]
            }
        },
        {
            "name": "seek_and_export",
            "description": "Move the playhead to a timestamp in Directr Studio and/or export the project to .avi, .mp4, .gif, .png, or .wav.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "seek": { "type": "number" },
                    "export_path": { "type": "string" },
                    "at": { "type": "number" }
                }
            }
        }
    ])
}
