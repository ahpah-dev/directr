//! 2D skeletal character rigging: FK/IK pose solver, easing curves, pose presets & articulated rendering.
use crate::canvas::{hex, lerp_rgb, BlendMode, Canvas, Rgb};
use crate::scene::Item;
use serde::{Deserialize, Serialize};

pub const EXPRESSIONS: &[(&str, &str)] = &[
    ("neutral", "Neutral"),
    ("happy", "Happy"),
    ("serious", "Serious"),
    ("shocked", "Shocked"),
    ("thinking", "Thinking"),
    ("angry", "Angry"),
    ("sad", "Sad"),
    ("wink", "Wink"),
];

pub const RIG_EASES: &[(&str, &str)] = &[
    ("smooth", "Smooth"),
    ("spring", "Spring"),
    ("linear", "Linear"),
    ("step", "Step"),
];

pub const POSE_PRESETS: &[(&str, &str)] = &[
    ("idle", "Idle"),
    ("wave", "Wave Hi"),
    ("point", "Point Right"),
    ("thinking", "Thinking"),
    ("present", "Present"),
    ("cheer", "Victory"),
    ("shocked", "Shocked"),
    ("crossed", "Arms Crossed"),
    ("run_stride", "Run Stride"),
    ("jump", "Jump"),
    ("sit", "Sit / Desk"),
];

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct RigPose {
    pub torso_lean: f32,  // deg (-45..45)
    pub head_rot: f32,    // deg (-45..45)
    pub l_shoulder: f32,  // deg (-175..175)
    pub l_elbow: f32,     // deg (-155..155)
    pub r_shoulder: f32,  // deg (-175..175)
    pub r_elbow: f32,     // deg (-155..155)
    pub l_hip: f32,       // deg (-125..125)
    pub l_knee: f32,      // deg (-135..135)
    pub r_hip: f32,       // deg (-125..125)
    pub r_knee: f32,      // deg (-135..135)
    pub hip_y: f32,       // -0.3..0.3 vertical body offset
    pub expression: String,
    pub lip_sync: bool,
}

impl Default for RigPose {
    fn default() -> Self {
        Self {
            torso_lean: 0.0,
            head_rot: 0.0,
            l_shoulder: 14.0,
            l_elbow: -12.0,
            r_shoulder: -14.0,
            r_elbow: 12.0,
            l_hip: 4.0,
            l_knee: 2.0,
            r_hip: -4.0,
            r_knee: -2.0,
            hip_y: 0.0,
            expression: "neutral".into(),
            lip_sync: true,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct RigKeyframe {
    pub time: f32,
    pub pose: RigPose,
    pub ease: String, // smooth | spring | linear | step
}

impl Default for RigKeyframe {
    fn default() -> Self {
        Self {
            time: 0.0,
            pose: RigPose::default(),
            ease: "smooth".into(),
        }
    }
}

pub fn pose_preset(id: &str) -> RigPose {
    match id {
        "wave" => RigPose {
            torso_lean: -4.0,
            head_rot: 5.0,
            l_shoulder: 16.0,
            l_elbow: -16.0,
            r_shoulder: -142.0,
            r_elbow: -36.0,
            expression: "happy".into(),
            ..RigPose::default()
        },
        "point" => RigPose {
            torso_lean: 7.0,
            head_rot: -3.0,
            l_shoulder: 18.0,
            l_elbow: -18.0,
            r_shoulder: -88.0,
            r_elbow: -4.0,
            expression: "serious".into(),
            ..RigPose::default()
        },
        "thinking" => RigPose {
            torso_lean: -3.0,
            head_rot: 8.0,
            l_shoulder: 22.0,
            l_elbow: -35.0,
            r_shoulder: -34.0,
            r_elbow: -118.0,
            expression: "thinking".into(),
            ..RigPose::default()
        },
        "present" => RigPose {
            torso_lean: 2.0,
            l_shoulder: 56.0,
            l_elbow: 46.0,
            r_shoulder: -64.0,
            r_elbow: -52.0,
            expression: "happy".into(),
            ..RigPose::default()
        },
        "cheer" => RigPose {
            torso_lean: -2.0,
            head_rot: -4.0,
            l_shoulder: 142.0,
            l_elbow: 24.0,
            r_shoulder: -142.0,
            r_elbow: -24.0,
            l_hip: 12.0,
            r_hip: -12.0,
            hip_y: -0.04,
            expression: "happy".into(),
            ..RigPose::default()
        },
        "shocked" => RigPose {
            torso_lean: -9.0,
            head_rot: -6.0,
            l_shoulder: 112.0,
            l_elbow: 62.0,
            r_shoulder: -112.0,
            r_elbow: -62.0,
            l_hip: 10.0,
            l_knee: 12.0,
            r_hip: -10.0,
            r_knee: -12.0,
            hip_y: 0.03,
            expression: "shocked".into(),
            ..RigPose::default()
        },
        "crossed" => RigPose {
            torso_lean: -2.0,
            l_shoulder: 24.0,
            l_elbow: 78.0,
            r_shoulder: -24.0,
            r_elbow: -78.0,
            expression: "serious".into(),
            ..RigPose::default()
        },
        "run_stride" => RigPose {
            torso_lean: 14.0,
            head_rot: -8.0,
            l_shoulder: 54.0,
            l_elbow: -82.0,
            r_shoulder: -58.0,
            r_elbow: -74.0,
            l_hip: -46.0,
            l_knee: 68.0,
            r_hip: 42.0,
            r_knee: 36.0,
            hip_y: 0.04,
            expression: "serious".into(),
            ..RigPose::default()
        },
        "jump" => RigPose {
            torso_lean: -4.0,
            l_shoulder: 126.0,
            l_elbow: 28.0,
            r_shoulder: -126.0,
            r_elbow: -28.0,
            l_hip: 32.0,
            l_knee: 56.0,
            r_hip: -24.0,
            r_knee: 64.0,
            hip_y: -0.10,
            expression: "happy".into(),
            ..RigPose::default()
        },
        "sit" => RigPose {
            torso_lean: 4.0,
            l_shoulder: 26.0,
            l_elbow: -54.0,
            r_shoulder: -26.0,
            r_elbow: 54.0,
            l_hip: -82.0,
            l_knee: 86.0,
            r_hip: -76.0,
            r_knee: 82.0,
            hip_y: 0.16,
            expression: "neutral".into(),
            ..RigPose::default()
        },
        _ => RigPose::default(),
    }
}

fn ease_val(u: f32, mode: &str) -> f32 {
    let u = u.clamp(0.0, 1.0);
    match mode {
        "step" => {
            if u >= 1.0 {
                1.0
            } else {
                0.0
            }
        }
        "linear" => u,
        "spring" => {
            if u <= 0.0 {
                0.0
            } else if u >= 1.0 {
                1.0
            } else {
                let s = 1.0 - (-7.0 * u).exp() * (u * 14.0).cos();
                s.clamp(-0.15, 1.18)
            }
        }
        _ => u * u * (3.0 - 2.0 * u),
    }
}

pub fn lerp_pose(a: &RigPose, b: &RigPose, t: f32) -> RigPose {
    let l = |x: f32, y: f32| x + (y - x) * t;
    RigPose {
        torso_lean: l(a.torso_lean, b.torso_lean),
        head_rot: l(a.head_rot, b.head_rot),
        l_shoulder: l(a.l_shoulder, b.l_shoulder),
        l_elbow: l(a.l_elbow, b.l_elbow),
        r_shoulder: l(a.r_shoulder, b.r_shoulder),
        r_elbow: l(a.r_elbow, b.r_elbow),
        l_hip: l(a.l_hip, b.l_hip),
        l_knee: l(a.l_knee, b.l_knee),
        r_hip: l(a.r_hip, b.r_hip),
        r_knee: l(a.r_knee, b.r_knee),
        hip_y: l(a.hip_y, b.hip_y),
        expression: if t < 0.5 { a.expression.clone() } else { b.expression.clone() },
        lip_sync: if t < 0.5 { a.lip_sync } else { b.lip_sync },
    }
}

/// Evaluates the character pose at scene-local time `st`, blending keyframes + secondary action.
pub fn eval_pose(base: &RigPose, keys: &[RigKeyframe], action: &str, st: f32) -> RigPose {
    let mut p = if keys.is_empty() {
        base.clone()
    } else {
        let mut sorted: Vec<&RigKeyframe> = keys.iter().collect();
        sorted.sort_by(|a, b| a.time.total_cmp(&b.time));
        if st <= sorted[0].time {
            sorted[0].pose.clone()
        } else if st >= sorted[sorted.len() - 1].time {
            sorted[sorted.len() - 1].pose.clone()
        } else {
            let mut out = sorted[0].pose.clone();
            for w in sorted.windows(2) {
                if st >= w[0].time && st <= w[1].time {
                    let span = (w[1].time - w[0].time).max(1e-4);
                    let u = ease_val((st - w[0].time) / span, &w[1].ease);
                    out = lerp_pose(&w[0].pose, &w[1].pose, u);
                    break;
                }
            }
            out
        }
    };

    // Layer procedural action motion subtly on top
    match action {
        "walk" => {
            let s = (st * 7.2).sin();
            let c = (st * 7.2).cos();
            p.torso_lean += 3.5;
            p.hip_y -= c.abs() * 0.025;
            p.l_hip += s * 28.0;
            p.l_knee += (-c).max(0.0) * 32.0;
            p.r_hip -= s * 28.0;
            p.r_knee += c.max(0.0) * 32.0;
            p.l_shoulder -= s * 22.0;
            p.r_shoulder += s * 22.0;
            p.l_elbow -= 14.0;
            p.r_elbow += 14.0;
        }
        "run" => {
            let s = (st * 12.5).sin();
            let c = (st * 12.5).cos();
            p.torso_lean += 12.0;
            p.head_rot -= 6.0;
            p.hip_y -= c.abs() * 0.045;
            p.l_hip += s * 46.0;
            p.l_knee += (0.4 - c * 0.5).max(0.0) * 58.0;
            p.r_hip -= s * 46.0;
            p.r_knee += (0.4 + c * 0.5).max(0.0) * 58.0;
            p.l_shoulder -= s * 48.0;
            p.l_elbow = -78.0;
            p.r_shoulder += s * 48.0;
            p.r_elbow = -78.0;
        }
        "head_tilt" | "nod" => {
            p.head_rot += (st * 2.1).sin() * 7.5;
            p.torso_lean += (st * 1.1).sin() * 2.0;
        }
        "wave" => {
            p.r_shoulder = -138.0 + (st * 6.5).sin() * 14.0;
            p.r_elbow = -32.0 + (st * 6.5).cos() * 18.0;
            p.head_rot += 4.0;
        }
        "point" => {
            p.r_shoulder = -88.0 + (st * 3.0).sin() * 4.0;
            p.r_elbow = -4.0;
            p.torso_lean += 5.0;
        }
        "victory" | "cheer" => {
            let b = (st * 5.0).sin().abs();
            p.l_shoulder = 138.0 + b * 12.0;
            p.r_shoulder = -138.0 - b * 12.0;
            p.l_elbow = 24.0;
            p.r_elbow = -24.0;
            p.hip_y -= b * 0.04;
        }
        "slump" => {
            p.torso_lean += 11.0;
            p.head_rot += 14.0;
            p.l_shoulder += 8.0;
            p.r_shoulder -= 8.0;
            p.hip_y += 0.05;
        }
        "jump" => {
            let j = (st * 4.0).sin().max(0.0).powi(2);
            p.hip_y -= j * 0.14;
            p.l_shoulder += j * 70.0;
            p.r_shoulder -= j * 70.0;
            p.l_knee += j * 45.0;
            p.r_knee += j * 45.0;
        }
        "talking" | "present" => {
            let g = (st * 3.2).sin();
            p.head_rot += (st * 2.4).sin() * 4.0;
            p.l_shoulder += 14.0 + g * 12.0;
            p.l_elbow += 22.0 + (st * 4.5).cos() * 14.0;
            p.r_shoulder -= 18.0 - g * 14.0;
            p.r_elbow -= 24.0 - (st * 4.5).sin() * 16.0;
        }
        "shrug" => {
            let u = (st * 2.2).sin() * 0.5 + 0.5;
            p.l_shoulder += u * 35.0;
            p.l_elbow += u * 55.0;
            p.r_shoulder -= u * 35.0;
            p.r_elbow -= u * 55.0;
            p.head_rot += u * 8.0;
        }
        _ => {
            // Subtle living breath
            p.torso_lean += (st * 1.4).sin() * 1.0;
            p.head_rot += (st * 0.9).sin() * 1.6;
        }
    }
    p
}

#[derive(Clone, Copy, Debug)]
pub struct SkeletonPts {
    pub hip_root: (f32, f32),
    pub chest: (f32, f32),
    pub neck: (f32, f32),
    pub head: (f32, f32),
    pub l_shoulder: (f32, f32),
    pub l_elbow: (f32, f32),
    pub l_hand: (f32, f32),
    pub r_shoulder: (f32, f32),
    pub r_elbow: (f32, f32),
    pub r_hand: (f32, f32),
    pub l_hip: (f32, f32),
    pub l_knee: (f32, f32),
    pub l_foot: (f32, f32),
    pub r_hip: (f32, f32),
    pub r_knee: (f32, f32),
    pub r_foot: (f32, f32),
    pub head_angle: f32,
    pub torso_angle: f32,
    pub upper_arm: f32,
    pub forearm: f32,
    pub thigh: f32,
    pub shin: f32,
}

/// Forward kinematics solver producing exact canvas coordinates for every rig bone/joint.
pub fn solve_fk(
    bx: f32,
    by: f32,
    u: f32,
    body_w: f32,
    head_sc: f32,
    flip: f32,
    base_angle: f32,
    pose: &RigPose,
) -> SkeletonPts {
    let h_tot = u * 1.65;
    let torso_len = h_tot * 0.34;
    let upper_arm = h_tot * 0.175;
    let forearm = h_tot * 0.165;
    let thigh = h_tot * 0.21;
    let shin = h_tot * 0.21;

    let (sa, ca) = base_angle.sin_cos();
    let world = |lx: f32, ly: f32| -> (f32, f32) {
        let rx = lx * flip;
        (bx + rx * ca - ly * sa, by + rx * sa + ly * ca)
    };
    let step = |orig: (f32, f32), deg: f32, len: f32| -> (f32, f32) {
        // 0 deg points straight down (+ly); positive bends outward/forward along flip
        let rad = (deg * flip).to_radians() + base_angle;
        let dx = -rad.sin() * len * flip;
        let dy = rad.cos() * len;
        (orig.0 + dx, orig.1 + dy)
    };

    let hip_local = (0.0, -h_tot * (0.42 - pose.hip_y));
    let hip_root = world(hip_local.0, hip_local.1);

    let lean_rad = pose.torso_lean.to_radians();
    let chest_local = (
        hip_local.0 + lean_rad.sin() * torso_len,
        hip_local.1 - lean_rad.cos() * torso_len,
    );
    let chest = world(chest_local.0, chest_local.1);

    let neck_local = (
        chest_local.0 + lean_rad.sin() * (u * 0.08),
        chest_local.1 - lean_rad.cos() * (u * 0.08),
    );
    let neck = world(neck_local.0, neck_local.1);

    let head_rad = (pose.torso_lean + pose.head_rot).to_radians();
    let head_dist = u * 0.145 * head_sc.max(0.85);
    let head = world(
        neck_local.0 + head_rad.sin() * head_dist,
        neck_local.1 - head_rad.cos() * head_dist,
    );

    let sh_off_x = u * 0.19 * body_w;
    let sh_off_y = u * 0.03;
    let l_shoulder = world(
        chest_local.0 - lean_rad.cos() * sh_off_x,
        chest_local.1 - lean_rad.sin() * sh_off_x + sh_off_y,
    );
    let r_shoulder = world(
        chest_local.0 + lean_rad.cos() * sh_off_x,
        chest_local.1 + lean_rad.sin() * sh_off_x + sh_off_y,
    );

    let l_sh_ang = pose.torso_lean + pose.l_shoulder;
    let l_elbow = step(l_shoulder, l_sh_ang, upper_arm);
    let l_hand = step(l_elbow, l_sh_ang + pose.l_elbow, forearm);

    let r_sh_ang = pose.torso_lean + pose.r_shoulder;
    let r_elbow = step(r_shoulder, r_sh_ang, upper_arm);
    let r_hand = step(r_elbow, r_sh_ang + pose.r_elbow, forearm);

    let hip_off_x = u * 0.095 * body_w;
    let l_hip = world(hip_local.0 - hip_off_x, hip_local.1);
    let r_hip = world(hip_local.0 + hip_off_x, hip_local.1);

    let l_knee = step(l_hip, pose.l_hip, thigh);
    let l_foot = step(l_knee, pose.l_hip + pose.l_knee, shin);

    let r_knee = step(r_hip, pose.r_hip, thigh);
    let r_foot = step(r_knee, pose.r_hip + pose.r_knee, shin);

    SkeletonPts {
        hip_root,
        chest,
        neck,
        head,
        l_shoulder,
        l_elbow,
        l_hand,
        r_shoulder,
        r_elbow,
        r_hand,
        l_hip,
        l_knee,
        l_foot,
        r_hip,
        r_knee,
        r_foot,
        head_angle: base_angle + head_rad * flip,
        torso_angle: base_angle + lean_rad * flip,
        upper_arm,
        forearm,
        thigh,
        shin,
    }
}

/// 2-bone analytical Inverse Kinematics solver: returns `(root_deg, mid_deg)` so end effector reaches `target`.
pub fn solve_2bone_ik(
    origin: (f32, f32),
    target: (f32, f32),
    l1: f32,
    l2: f32,
    bend_sign: f32,
    flip: f32,
    parent_deg: f32,
    base_angle: f32,
) -> (f32, f32) {
    let dx = target.0 - origin.0;
    let dy = target.1 - origin.1;
    let max_r = (l1 + l2) * 0.995;
    let min_r = (l1 - l2).abs().max(2.0);
    let dist = (dx * dx + dy * dy).sqrt().clamp(min_r, max_r);

    // Direction angle in local downward frame matching `step` in solve_fk
    let ca = (-base_angle).cos();
    let sa = (-base_angle).sin();
    let ldx = (dx * ca - dy * sa) * flip;
    let ldy = dx * sa + dy * ca;
    let aim_deg = (-ldx).atan2(ldy).to_degrees();

    let cos_a = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
    let a = cos_a.acos().to_degrees();

    let cos_b = ((l1 * l1 + l2 * l2 - dist * dist) / (2.0 * l1 * l2)).clamp(-1.0, 1.0);
    let b = cos_b.acos().to_degrees();

    let root_deg = aim_deg - bend_sign * a - parent_deg;
    let mid_deg = bend_sign * (180.0 - b);
    (root_deg.clamp(-175.0, 175.0), mid_deg.clamp(-155.0, 155.0))
}

fn draw_limb(
    cv: &mut Canvas,
    a: (f32, f32),
    b: (f32, f32),
    radius: f32,
    col: Rgb,
    alpha: f32,
    mode: BlendMode,
) {
    cv.line_mode(a.0, a.1, b.0, b.1, radius * 2.0, col, alpha, mode);
    cv.circle_mode(a.0, a.1, radius, col, alpha, mode);
    cv.circle_mode(b.0, b.1, radius, col, alpha, mode);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_articulated_character(
    cv: &mut Canvas,
    it: &Item,
    bx: f32,
    by: f32,
    sc: f32,
    st: f32,
    angle: f32,
    lmul: [f32; 3],
    alpha: f32,
    style_id: &str,
    voice_amp: f32,
) {
    let flip = if it.mirror { -1.0 } else { 1.0 };
    let is_sil = it.sprite == "silhouette" || style_id == "shadow";
    let mode = BlendMode::from_str(&it.blend);
    let base = hex(&it.color);
    let pcol = |key: &str, default: Rgb| -> Rgb { it.palette.get(key).map_or(default, |s| hex(s)) };
    let pstr = |key: &str, default: &str| -> String {
        it.palette.get(key).cloned().unwrap_or_else(|| default.to_string())
    };
    let pf32 = |key: &str, default: f32| -> f32 {
        it.palette.get(key).and_then(|s| s.parse::<f32>().ok()).unwrap_or(default)
    };

    let mul = |c: Rgb| -> Rgb {
        if is_sil {
            [12, 14, 18]
        } else {
            [
                (c[0] as f32 * lmul[0]).min(255.0) as u8,
                (c[1] as f32 * lmul[1]).min(255.0) as u8,
                (c[2] as f32 * lmul[2]).min(255.0) as u8,
            ]
        }
    };

    let suit = mul(base);
    let suit_hi = mul(lerp_rgb(base, [255, 255, 255], 0.14));
    let sleeve = mul(lerp_rgb(base, [0, 0, 0], 0.10));
    let shirt = mul(pcol("shirt", [238, 240, 245]));
    let skin = mul(pcol("skin", [236, 194, 156]));
    let skin_dark = mul(lerp_rgb(pcol("skin", [236, 194, 156]), [120, 60, 40], 0.22));
    let hair = mul(pcol("hair", [36, 28, 24]));
    let tie = mul(pcol("tie", [220, 38, 38]));
    let pants = mul(pcol("pants", lerp_rgb(base, [10, 12, 18], 0.45)));
    let pants_hi = mul(lerp_rgb(pcol("pants", lerp_rgb(base, [10, 12, 18], 0.45)), [255, 255, 255], 0.10));
    let hat_col = mul(pcol("hat", [24, 24, 28]));
    let shoe_col = mul(pcol("shoes", [18, 18, 22]));

    let head_sc = pf32("head_scale", 1.0).clamp(0.65, 1.6);
    let body_w = pf32("body_width", 1.0).clamp(0.7, 1.5);
    let hair_style = pstr("hair_style", "short");
    let hat_style = pstr("hat_style", if it.sprite == "detective" { "fedora" } else { "none" });
    let eyewear = pstr("eyewear", if it.sprite == "dino_director" { "shades" } else { "none" });

    let u = 96.0 * sc;
    let pose = eval_pose(&it.rig, &it.rig_keys, &it.action, st);
    let sk = solve_fk(bx, by, u, body_w, head_sc, flip, angle, &pose);

    // Expressive lip-sync mouth openness from voice track OR talking action
    let talk_wave = if pose.lip_sync && voice_amp > 0.04 {
        (voice_amp * 1.35 * ((st * 18.0).sin().abs() * 0.45 + 0.55)).clamp(0.0, 1.0)
    } else if matches!(it.action.as_str(), "talking" | "present") {
        ((st * 14.0).sin().abs() * 0.7).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // Special Dino Director rig (articulated limbs, tail & mouth sync)
    if it.sprite == "dino_director" {
        let g = mul(if it.color == "#ffffff" || it.color == "#fbbf24" { [251, 191, 36] } else { base });
        let g_dark = mul(pcol("pants", lerp_rgb(g, [180, 90, 0], 0.45)));
        let tail_wag = (st * 2.4).sin() * u * 0.08;
        let tail_pts = [
            sk.hip_root,
            (sk.hip_root.0 - flip * u * 0.26, sk.hip_root.1 + u * 0.06),
            (sk.hip_root.0 - flip * u * 0.44, sk.hip_root.1 - u * 0.04 + tail_wag),
        ];
        draw_limb(cv, tail_pts[0], tail_pts[1], u * 0.11, g_dark, alpha, mode);
        draw_limb(cv, tail_pts[1], tail_pts[2], u * 0.06, g_dark, alpha, mode);

        draw_limb(cv, sk.l_hip, sk.l_knee, u * 0.085, g_dark, alpha, mode);
        draw_limb(cv, sk.l_knee, sk.l_foot, u * 0.075, g_dark, alpha, mode);
        draw_limb(cv, sk.r_hip, sk.r_knee, u * 0.085, g, alpha, mode);
        draw_limb(cv, sk.r_knee, sk.r_foot, u * 0.075, g, alpha, mode);

        draw_limb(cv, sk.hip_root, sk.chest, u * 0.25 * body_w, g, alpha, mode);

        // Head & snout with lip-sync jaw
        cv.rounded_rect_rot(sk.head.0 + flip * u * 0.08, sk.head.1, u * 0.62 * head_sc, u * 0.36 * head_sc, sk.head_angle, u * 0.14, g, alpha, mode);
        if talk_wave > 0.08 {
            cv.rounded_rect_rot(
                sk.head.0 + flip * u * 0.22 * head_sc,
                sk.head.1 + u * 0.08 * head_sc,
                u * 0.22 * head_sc,
                u * 0.09 * talk_wave * head_sc,
                sk.head_angle,
                3.0,
                [48, 18, 22],
                alpha,
                mode,
            );
        }
        if eyewear != "none" {
            cv.rounded_rect_rot(sk.head.0 + flip * u * 0.13, sk.head.1 - u * 0.03, u * 0.42 * head_sc, u * 0.11 * head_sc, sk.head_angle, u * 0.03, [15, 15, 20], alpha, mode);
        }
        // Arms + clapperboard in right hand
        draw_limb(cv, sk.l_shoulder, sk.l_elbow, u * 0.055, g_dark, alpha, mode);
        draw_limb(cv, sk.l_elbow, sk.l_hand, u * 0.048, g_dark, alpha, mode);
        draw_limb(cv, sk.r_shoulder, sk.r_elbow, u * 0.055, g, alpha, mode);
        draw_limb(cv, sk.r_elbow, sk.r_hand, u * 0.048, g, alpha, mode);
        cv.rounded_rect_rot(sk.r_hand.0, sk.r_hand.1, u * 0.32, u * 0.24, sk.torso_angle - 0.12, 2.0, [24, 24, 28], alpha, mode);
        cv.rounded_rect_rot(sk.r_hand.0, sk.r_hand.1 - u * 0.12, u * 0.32, u * 0.06, sk.torso_angle - 0.12, 1.0, tie, alpha, mode);
        return;
    }

    // 1. Back Arm (when reaching behind or normal depth)
    let arm_r = (u * 0.046 * body_w).max(2.0);
    draw_limb(cv, sk.l_shoulder, sk.l_elbow, arm_r, sleeve, alpha, mode);
    draw_limb(cv, sk.l_elbow, sk.l_hand, arm_r * 0.88, sleeve, alpha, mode);
    cv.circle_mode(sk.l_hand.0, sk.l_hand.1, u * 0.038, skin, alpha, mode);

    // 2. Articulated Legs (thigh + knee + shin + shoes)
    let leg_r = (u * 0.062 * body_w).max(2.5);
    draw_limb(cv, sk.l_hip, sk.l_knee, leg_r, pants, alpha, mode);
    draw_limb(cv, sk.l_knee, sk.l_foot, leg_r * 0.84, pants, alpha, mode);
    draw_limb(cv, sk.r_hip, sk.r_knee, leg_r, pants_hi, alpha, mode);
    draw_limb(cv, sk.r_knee, sk.r_foot, leg_r * 0.84, pants_hi, alpha, mode);

    let shoe_angle_l = angle + (pose.l_hip + pose.l_knee).to_radians() * 0.35 * flip;
    let shoe_angle_r = angle + (pose.r_hip + pose.r_knee).to_radians() * 0.35 * flip;
    cv.rounded_rect_rot(sk.l_foot.0 - flip * u * 0.02, sk.l_foot.1 + u * 0.02, u * 0.145, u * 0.058, shoe_angle_l, u * 0.022, shoe_col, alpha, mode);
    cv.rounded_rect_rot(sk.r_foot.0 + flip * u * 0.02, sk.r_foot.1 + u * 0.02, u * 0.145, u * 0.058, shoe_angle_r, u * 0.022, shoe_col, alpha, mode);

    // 3. Sculpted Articulated Torso / Jacket rotated by torso_lean
    let t_mid = ((sk.hip_root.0 + sk.chest.0) * 0.5, (sk.hip_root.1 + sk.chest.1) * 0.5);
    let t_len = ((sk.chest.0 - sk.hip_root.0).hypot(sk.chest.1 - sk.hip_root.1)).max(4.0);
    let (ts, tc) = sk.torso_angle.sin_cos();
    let tpt = |lx: f32, ly: f32| -> (f32, f32) {
        let rx = lx * flip;
        (t_mid.0 + rx * tc - ly * ts, t_mid.1 + rx * ts + ly * tc)
    };
    let jacket_pts = [
        tpt(-u * 0.215 * body_w, -t_len * 0.52),
        tpt(u * 0.215 * body_w, -t_len * 0.52),
        tpt(u * 0.165 * body_w, t_len * 0.52),
        tpt(-u * 0.165 * body_w, t_len * 0.52),
    ];
    cv.polygon(&jacket_pts, suit, alpha, mode);
    // Subtle shoulder / chest lighting highlight strip
    let hi_pts = [
        tpt(-u * 0.20 * body_w, -t_len * 0.50),
        tpt(0.0, -t_len * 0.50),
        tpt(0.0, t_len * 0.45),
        tpt(-u * 0.15 * body_w, t_len * 0.45),
    ];
    cv.polygon(&hi_pts, suit_hi, alpha * 0.42, mode);

    if it.sprite == "executive" || it.sprite == "detective" || it.palette.contains_key("tie") {
        let v_shirt = [
            tpt(-u * 0.068, -t_len * 0.54),
            tpt(u * 0.068, -t_len * 0.54),
            tpt(0.0, t_len * 0.02),
        ];
        cv.polygon(&v_shirt, shirt, alpha, mode);
        let tie_pts = [
            tpt(-u * 0.018, -t_len * 0.50),
            tpt(u * 0.018, -t_len * 0.50),
            tpt(u * 0.026, -t_len * 0.06),
            tpt(0.0, t_len * 0.08),
            tpt(-u * 0.026, -t_len * 0.06),
        ];
        cv.polygon(&tie_pts, tie, alpha, mode);
    }

    // 4. Neck & Head rotated by torso_lean + head_rot
    draw_limb(cv, sk.chest, sk.neck, u * 0.042, skin_dark, alpha, mode);
    let head_r = u * 0.14 * head_sc;
    cv.circle_mode(sk.head.0, sk.head.1, head_r, skin, alpha, mode);

    let (hs, hc) = sk.head_angle.sin_cos();
    let hpt = |lx: f32, ly: f32| -> (f32, f32) {
        let rx = lx * flip;
        (sk.head.0 + rx * hc - ly * hs, sk.head.1 + rx * hs + ly * hc)
    };

    // Hair
    match hair_style.as_str() {
        "bald" => {}
        "tall" => {
            let hp = hpt(0.0, -head_r * 0.72);
            cv.rounded_rect_rot(hp.0, hp.1, head_r * 2.05, head_r * 1.15, sk.head_angle, head_r * 0.4, hair, alpha, mode);
        }
        "spiky" => {
            for dx in [-0.62, 0.0, 0.62] {
                let sp = [
                    hpt((dx - 0.36) * head_r, -head_r * 0.55),
                    hpt(dx * head_r, -head_r * 1.42),
                    hpt((dx + 0.36) * head_r, -head_r * 0.55),
                ];
                cv.polygon(&sp, hair, alpha, mode);
            }
        }
        _ => {
            let hp = hpt(0.0, -head_r * 0.66);
            cv.rounded_rect_rot(hp.0, hp.1, head_r * 1.92, head_r * 0.82, sk.head_angle, head_r * 0.38, hair, alpha, mode);
        }
    }

    // Hats
    match hat_style.as_str() {
        "fedora" => {
            let brim = hpt(0.0, -head_r * 0.74);
            cv.rounded_rect_rot(brim.0, brim.1, head_r * 3.0, head_r * 0.34, sk.head_angle, 2.0, hat_col, alpha, mode);
            let crown = hpt(0.0, -head_r * 1.10);
            cv.rounded_rect_rot(crown.0, crown.1, head_r * 1.8, head_r * 0.78, sk.head_angle, 3.0, hat_col, alpha, mode);
        }
        "cap" => {
            let dome = hpt(0.0, -head_r * 0.78);
            cv.rounded_rect_rot(dome.0, dome.1, head_r * 1.95, head_r * 0.78, sk.head_angle, 6.0, hat_col, alpha, mode);
            let visor = hpt(head_r * 0.85, -head_r * 0.56);
            cv.rounded_rect_rot(visor.0, visor.1, head_r * 1.6, head_r * 0.28, sk.head_angle, 2.0, hat_col, alpha, mode);
        }
        "crown" => {
            let cr = [
                hpt(-head_r * 0.8, -head_r * 0.8),
                hpt(-head_r * 0.8, -head_r * 1.45),
                hpt(-head_r * 0.28, -head_r * 1.05),
                hpt(0.0, -head_r * 1.62),
                hpt(head_r * 0.28, -head_r * 1.05),
                hpt(head_r * 0.8, -head_r * 1.45),
                hpt(head_r * 0.8, -head_r * 0.8),
            ];
            cv.polygon(&cr, mul([251, 191, 36]), alpha, mode);
        }
        _ => {}
    }

    // Expressive Face: Natural blink + Brows + Eyes/Eyewear + Lip-sync mouth
    if !is_sil {
        let e1 = hpt(-head_r * 0.34, -head_r * 0.04);
        let e2 = hpt(head_r * 0.34, -head_r * 0.04);
        let blink = ((st + bx * 0.01) % 3.4) > 3.28;

        match eyewear.as_str() {
            "shades" => {
                cv.rounded_rect_rot(e1.0, e1.1, head_r * 0.62, head_r * 0.34, sk.head_angle, 2.0, [14, 14, 18], alpha, mode);
                cv.rounded_rect_rot(e2.0, e2.1, head_r * 0.62, head_r * 0.34, sk.head_angle, 2.0, [14, 14, 18], alpha, mode);
                let br = hpt(0.0, -head_r * 0.04);
                cv.rounded_rect_rot(br.0, br.1, head_r * 0.3, head_r * 0.1, sk.head_angle, 0.5, [14, 14, 18], alpha, mode);
            }
            "glasses" => {
                cv.ring(e1.0, e1.1, head_r * 0.27, 1.8, [30, 30, 38], alpha);
                cv.ring(e2.0, e2.1, head_r * 0.27, 1.8, [30, 30, 38], alpha);
                let er = (head_r * 0.11).max(1.2);
                cv.circle_mode(e1.0, e1.1, er, [22, 22, 26], alpha, mode);
                cv.circle_mode(e2.0, e2.1, er, [22, 22, 26], alpha, mode);
            }
            _ => {
                if blink {
                    cv.rounded_rect_rot(e1.0, e1.1, head_r * 0.28, (head_r * 0.07).max(1.5), sk.head_angle, 1.0, [28, 24, 24], alpha, mode);
                    cv.rounded_rect_rot(e2.0, e2.1, head_r * 0.28, (head_r * 0.07).max(1.5), sk.head_angle, 1.0, [28, 24, 24], alpha, mode);
                } else {
                    let er = (head_r * 0.13).max(1.4);
                    cv.circle_mode(e1.0, e1.1, er, [22, 22, 26], alpha, mode);
                    if pose.expression == "wink" {
                        cv.rounded_rect_rot(e2.0, e2.1, head_r * 0.30, (head_r * 0.08).max(1.5), sk.head_angle, 1.0, [28, 24, 24], alpha, mode);
                    } else {
                        cv.circle_mode(e2.0, e2.1, er, [22, 22, 26], alpha, mode);
                    }
                }
            }
        }

        // Eyebrows for non-neutral emotions
        let (b_tilt, b_raise) = match pose.expression.as_str() {
            "angry" => (0.36, -0.02),
            "sad" => (-0.28, 0.04),
            "shocked" => (0.0, 0.18),
            "thinking" => (-0.18, 0.08),
            "serious" => (0.14, -0.02),
            _ => (0.0, 0.06),
        };
        let b1 = hpt(-head_r * 0.34, -head_r * (0.28 + b_raise));
        let b2 = hpt(head_r * 0.34, -head_r * (0.28 + b_raise));
        cv.rounded_rect_rot(b1.0, b1.1, head_r * 0.34, (head_r * 0.08).max(1.5), sk.head_angle + b_tilt * flip, 1.0, hair, alpha, mode);
        cv.rounded_rect_rot(b2.0, b2.1, head_r * 0.34, (head_r * 0.08).max(1.5), sk.head_angle - b_tilt * flip, 1.0, hair, alpha, mode);

        // Mouth / Lip-Sync Viseme
        let m_pos = hpt(0.0, head_r * 0.42);
        if talk_wave > 0.08 {
            let mh = (head_r * (0.12 + 0.24 * talk_wave)).max(2.0);
            let mw = head_r * (0.36 + 0.12 * (1.0 - talk_wave));
            cv.rounded_rect_rot(m_pos.0, m_pos.1, mw, mh, sk.head_angle, mh * 0.45, [42, 16, 20], alpha, mode);
            if talk_wave > 0.42 {
                cv.rounded_rect_rot(m_pos.0, m_pos.1 - mh * 0.22, mw * 0.72, mh * 0.22, sk.head_angle, 1.0, [242, 240, 236], alpha, mode);
            }
        } else {
            match pose.expression.as_str() {
                "shocked" => cv.circle_mode(m_pos.0, m_pos.1, (head_r * 0.16).max(2.0), [42, 16, 20], alpha, mode),
                "happy" => cv.rounded_rect_rot(m_pos.0, m_pos.1, head_r * 0.44, (head_r * 0.14).max(2.0), sk.head_angle, head_r * 0.07, [58, 22, 24], alpha, mode),
                "sad" | "angry" => {
                    let mp = hpt(0.0, head_r * 0.46);
                    cv.rounded_rect_rot(mp.0, mp.1, head_r * 0.36, (head_r * 0.07).max(1.5), sk.head_angle - 0.08 * flip, 1.0, [58, 26, 26], alpha, mode);
                }
                _ => cv.rounded_rect_rot(m_pos.0, m_pos.1, head_r * 0.34, (head_r * 0.065).max(1.4), sk.head_angle, 1.0, [58, 28, 28], alpha, mode),
            }
        }
    }

    // 5. Front Arm in foreground
    draw_limb(cv, sk.r_shoulder, sk.r_elbow, arm_r, suit, alpha, mode);
    draw_limb(cv, sk.r_elbow, sk.r_hand, arm_r * 0.88, suit, alpha, mode);
    cv.circle_mode(sk.r_hand.0, sk.r_hand.1, u * 0.038, skin, alpha, mode);
}
