const STYLES = [
  { id: "documentary", name: "Documentary", badge: "Pro Look", top: "#0e0f14", bot: "#1d1f28", ground: "#16171d", hl: "#dc2626", hlFg: "#ffffff", tx: "#f7f6f1", desc: "Moody studio stage, subtle film grain, bold headlines & dramatic key light." },
  { id: "paper", name: "Paper", badge: "Cutout", top: "#efe6d2", bot: "#dfd1b4", ground: "#cbb994", hl: "#fbbf24", hlFg: "#111111", tx: "#1f1d1a", desc: "Tactile warm paper textures, cut-out drop shadows & taped archival titles." },
  { id: "doll", name: "Doll", badge: "Soft Studio", top: "#292338", bot: "#46395c", ground: "#3b2f4a", hl: "#f97316", hlFg: "#ffffff", tx: "#fff7ed", desc: "Cozy soft-lit miniature rooms with warm pastel depth and gentle shadows." },
  { id: "shadow", name: "Shadow", badge: "Noir", top: "#090b10", bot: "#242c3d", ground: "#07080c", hl: "#fbbf24", hlFg: "#090b10", tx: "#f8fafc", desc: "High-contrast backlit silhouettes against atmospheric fog and dramatic beams." },
  { id: "chalk", name: "Chalk", badge: "Blackboard", top: "#111815", bot: "#19231f", ground: null, hl: "#fde047", hlFg: "#111815", tx: "#f3f4f6", desc: "Matte slate blackboard with dusty white & pastel chalk graphics." },
  { id: "neon", name: "Neon", badge: "Cyber", top: "#050510", bot: "#160a2c", ground: "#0a0818", hl: "#ec4899", hlFg: "#ffffff", tx: "#f0f9ff", desc: "Midnight skyline darkness lit by electric cyan, magenta & gold bloom." },
  { id: "ember", name: "Ember", badge: "Drama", top: "#120907", bot: "#2e120b", ground: "#190c08", hl: "#f97316", hlFg: "#0a0503", tx: "#fff7ed", desc: "Smoldering charcoal atmosphere with glowing amber highlights and firelight." },
  { id: "pixel", name: "Pixel", badge: "Retro", top: "#1e293b", bot: "#38bdf8", ground: "#2d5a3c", hl: "#fbbf24", hlFg: "#111111", tx: "#ffffff", desc: "Chunky pixel-art world with crisp retro color blocks and arcade energy." },
  { id: "toon", name: "Toon", badge: "Animated", top: "#38bdf8", bot: "#bae6fd", ground: "#4ade80", hl: "#facc15", hlFg: "#0f172a", tx: "#0f172a", desc: "Bright storybook colors, crisp vector shapes, and lively motion." },
  { id: "voxel", name: "Voxel", badge: "Block 3D", top: "#1e3a5f", bot: "#60a5fa", ground: "#334155", hl: "#38bdf8", hlFg: "#082f49", tx: "#f8fafc", desc: "Clean isometric block aesthetic with crisp geometric shadows." },
  { id: "dino_city", name: "Dino City", badge: "Signature", top: "#1e1035", bot: "#f97316", ground: "#14111d", hl: "#fbbf24", hlFg: "#181024", tx: "#fffbeb", desc: "Golden sunset metropolis skyline with warm amber haze and street lights." },
  { id: "blank", name: "Blank", badge: "Clean", top: "#0b0b0e", bot: "#141419", ground: null, hl: "#fbbf24", hlFg: "#0b0b0e", tx: "#f7f6f1", desc: "Pure neutral dark studio canvas — bring your own photos, charts & layers." },
];

// Hero interactive clap toggle
const mascotBtn = document.getElementById("mascotBtn");
const clapBtn = document.getElementById("clapBtn");
const heroTitle = document.getElementById("heroTitle");
let clapped = false;
function toggleClap() {
  clapped = !clapped;
  mascotBtn.classList.toggle("snap", clapped);
  heroTitle.innerHTML = clapped
    ? 'Become a director.<br /><span class="grad">Not a timeline janitor.</span>'
    : 'Direct animated videos.<br /><span class="grad">Zero timeline bloat.</span>';
  clapBtn.textContent = clapped ? ">> Action! (reset) <<" : ">> Click to direct <<";
}
mascotBtn.addEventListener("click", toggleClap);
clapBtn.addEventListener("click", toggleClap);

// Tabs
document.querySelectorAll(".tab-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".tab-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById("panel-" + btn.dataset.tab).classList.add("active");
  });
});

// Copy install command
document.getElementById("copyCmd").addEventListener("click", (e) => {
  navigator.clipboard.writeText(document.getElementById("cmdBlock").textContent).then(() => {
    e.target.textContent = "Copied!";
    setTimeout(() => (e.target.textContent = "Copy"), 1500);
  });
});

// Populate Styles select + Styles Grid
const demoStyle = document.getElementById("demoStyle");
const stylesGrid = document.getElementById("stylesGrid");
let activeStyleId = "documentary";

function selectStyle(id) {
  activeStyleId = id;
  demoStyle.value = id;
  document.querySelectorAll(".style-card").forEach((c) => {
    c.classList.toggle("active", c.dataset.id === id);
  });
}

STYLES.forEach((st) => {
  const opt = document.createElement("option");
  opt.value = st.id;
  opt.textContent = st.name;
  demoStyle.appendChild(opt);

  const card = document.createElement("div");
  card.className = "style-card" + (st.id === activeStyleId ? " active" : "");
  card.dataset.id = st.id;
  card.innerHTML = `
    <div class="style-swatch" style="background:linear-gradient(180deg, ${st.top}, ${st.bot})">
      <span class="style-pill" style="background:${st.hl};color:${st.hlFg}">ABC</span>
    </div>
    <h3>${st.name}<span>${st.badge}</span></h3>
    <p>${st.desc}</p>
  `;
  card.addEventListener("click", () => {
    selectStyle(st.id);
    document.getElementById("action").scrollIntoView({ behavior: "smooth" });
  });
  stylesGrid.appendChild(card);
});
demoStyle.addEventListener("change", () => selectStyle(demoStyle.value));

// Interactive Stage Canvas
const canvas = document.getElementById("stageCanvas");
const ctx = canvas.getContext("2d");
const demoCam = document.getElementById("demoCam");
const demoPlay = document.getElementById("demoPlay");
const demoReset = document.getElementById("demoReset");
const demoText = document.getElementById("demoText");
const demoRot = document.getElementById("demoRot");
const demoInt = document.getElementById("demoInt");
const demoAmb = document.getElementById("demoAmb");
const demoShadow = document.getElementById("demoShadow");
const demoLightCatch = document.getElementById("demoLightCatch");

let playing = true;
let simTime = 0.8;
let lightPos = { x: 0.34, y: 0.25 };
let draggingLight = false;

demoPlay.addEventListener("click", () => {
  playing = !playing;
  demoPlay.textContent = playing ? "Pause" : "Play";
});
demoReset.addEventListener("click", () => {
  simTime = 0;
});

function setLightFromEvent(ev) {
  const r = canvas.getBoundingClientRect();
  lightPos.x = Math.max(0.05, Math.min(0.95, (ev.clientX - r.left) / r.width));
  lightPos.y = Math.max(0.05, Math.min(0.90, (ev.clientY - r.top) / r.height));
}
canvas.addEventListener("pointerdown", (ev) => {
  draggingLight = true;
  canvas.setPointerCapture(ev.pointerId);
  setLightFromEvent(ev);
});
canvas.addEventListener("pointermove", (ev) => {
  if (draggingLight) setLightFromEvent(ev);
});
canvas.addEventListener("pointerup", () => (draggingLight = false));

function drawStage(t) {
  const w = canvas.width;
  const h = canvas.height;
  const st = STYLES.find((s) => s.id === activeStyleId) || STYLES[0];
  const dur = 5.0;
  const localT = t % dur;
  const prog = localT / dur;

  // Camera transform
  let zoom = 1;
  let cx = w / 2;
  let cy = h / 2;
  const cam = demoCam.value;
  if (cam === "pull_out") zoom = 1.24 - 0.24 * prog;
  else if (cam === "slow_push") zoom = 1.0 + 0.16 * prog;
  else if (cam === "crash_zoom") zoom = 1.0 + 0.45 * Math.pow(Math.min(1, localT / 0.35), 3);
  else if (cam === "orbit") {
    zoom = 1.15;
    cx += Math.cos(prog * Math.PI * 2) * 28;
    cy += Math.sin(prog * Math.PI * 2) * 12;
  } else if (cam === "handheld") {
    zoom = 1.06;
    cx += Math.sin(t * 2.1) * 8;
    cy += Math.cos(t * 2.7) * 6;
  }

  ctx.save();
  // Background gradient
  const grad = ctx.createLinearGradient(0, 0, 0, h);
  grad.addColorStop(0, st.top);
  grad.addColorStop(1, st.bot);
  ctx.fillStyle = grad;
  ctx.fillRect(0, 0, w, h);

  // Camera transform around center
  ctx.translate(w / 2, h / 2);
  ctx.scale(zoom, zoom);
  ctx.translate(-cx, -cy);

  // Ground
  if (st.ground) {
    ctx.fillStyle = st.ground;
    ctx.fillRect(0, h * 0.84, w, h * 0.2);
  }

  // Spotlight radial glow
  const lx = lightPos.x * w;
  const ly = lightPos.y * h;
  const intensity = Number(demoInt.value) / 100;
  const ambient = Number(demoAmb.value) / 100;
  const spot = ctx.createRadialGradient(lx, ly, 10, lx, ly, w * 0.65);
  spot.addColorStop(0, `rgba(255, 240, 210, ${0.38 * intensity})`);
  spot.addColorStop(1, "rgba(0, 0, 0, 0)");
  ctx.fillStyle = spot;
  ctx.fillRect(0, 0, w, h);

  // Dynamic cast shadow helper
  const drawShadow = (sx, sy, rx, ry) => {
    if (!demoShadow.checked) return;
    const dx = ((sx - lx) / w) * 65;
    ctx.save();
    ctx.fillStyle = "rgba(0,0,0,0.48)";
    ctx.beginPath();
    ctx.ellipse(sx + dx, sy, rx, ry, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  };

  // Character (Man in suit)
  const charX = w * 0.49;
  const charY = h * 0.84;
  drawShadow(charX, charY + 4, 48, 12);

  const catchBoost = demoLightCatch.checked
    ? Math.max(0.45, Math.min(1.2, ambient + (1 - Math.hypot(charX - lx, charY - 120 - ly) / (w * 0.7)) * intensity * 0.55))
    : 1;
  ctx.save();
  ctx.translate(charX, charY);
  const sway = Math.sin(t * 1.8) * 0.025;
  // Legs
  ctx.fillStyle = `rgb(${Math.round(18 * catchBoost)}, ${Math.round(24 * catchBoost)}, ${Math.round(38 * catchBoost)})`;
  ctx.fillRect(-20, -108, 16, 108);
  ctx.fillRect(4, -108, 16, 108);
  // Suit jacket
  ctx.fillStyle = `rgb(${Math.round(30 * catchBoost)}, ${Math.round(41 * catchBoost)}, ${Math.round(59 * catchBoost)})`;
  ctx.beginPath();
  ctx.moveTo(-34, -206);
  ctx.lineTo(34, -206);
  ctx.lineTo(25, -108);
  ctx.lineTo(-25, -108);
  ctx.closePath();
  ctx.fill();
  // Shirt + tie
  ctx.fillStyle = "#eef2f6";
  ctx.beginPath();
  ctx.moveTo(-10, -206);
  ctx.lineTo(10, -206);
  ctx.lineTo(0, -152);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = "#dc2626";
  ctx.fillRect(-3, -200, 6, 46);
  // Head
  ctx.rotate(sway);
  ctx.fillStyle = `rgb(${Math.round(235 * catchBoost)}, ${Math.round(192 * catchBoost)}, ${Math.round(154 * catchBoost)})`;
  ctx.beginPath();
  ctx.arc(0, -236, 22, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = "#241c18";
  ctx.beginPath();
  ctx.arc(0, -244, 22, Math.PI, Math.PI * 2);
  ctx.fill();
  ctx.restore();

  // Tilted Polaroid card
  const px = w * 0.69;
  const py = h * 0.49;
  const rot = (Number(demoRot.value) * Math.PI) / 180;
  drawShadow(px, py + 95, 76, 16);
  ctx.save();
  ctx.translate(px, py);
  ctx.rotate(rot);
  ctx.fillStyle = "rgba(0,0,0,0.4)";
  ctx.fillRect(-84, -92, 180, 206);
  ctx.fillStyle = "#f6f4ee";
  ctx.fillRect(-90, -98, 180, 206);
  ctx.fillStyle = "#0e131e";
  ctx.fillRect(-76, -84, 152, 144);
  ctx.fillStyle = "#fbbf24";
  ctx.fillRect(-54, -68, 108, 12);
  for (let r = 0; r < 3; r++) {
    for (let c = 0; c < 4; c++) {
      ctx.fillStyle = (r + c) % 2 === 0 ? "#fde047" : "#253047";
      ctx.fillRect(-54 + c * 28, -42 + r * 26, 20, 16);
    }
  }
  ctx.fillStyle = "#18181b";
  ctx.font = "700 18px Georgia, serif";
  ctx.textAlign = "center";
  ctx.fillText("Casino", 0, 88);
  ctx.restore();

  // Rich text with [highlight] box parsing
  const rawText = demoText.value || "2007 [OHIO]";
  const tokens = rawText.split(/(\[[^\]]+\])/).filter(Boolean);
  ctx.save();
  ctx.font = "800 44px 'Inter Tight', sans-serif";
  ctx.textBaseline = "middle";
  let totalW = 0;
  const parts = tokens.map((tok) => {
    const isHl = tok.startsWith("[") && tok.endsWith("]");
    const clean = isHl ? tok.slice(1, -1) : tok;
    const tw = ctx.measureText(clean).width + (isHl ? 24 : 0);
    totalW += tw;
    return { clean, isHl, tw };
  });
  let penX = w * 0.31 - totalW / 2;
  const ty = h * 0.56;
  parts.forEach((p) => {
    if (p.isHl) {
      ctx.fillStyle = st.hl;
      ctx.beginPath();
      ctx.roundRect(penX, ty - 28, p.tw, 56, 7);
      ctx.fill();
      ctx.fillStyle = st.hlFg;
      ctx.fillText(p.clean, penX + 12, ty + 2);
    } else {
      ctx.fillStyle = "rgba(0,0,0,0.55)";
      ctx.fillText(p.clean, penX + 3, ty + 5);
      ctx.fillStyle = st.tx;
      ctx.fillText(p.clean, penX, ty + 2);
    }
    penX += p.tw;
  });
  ctx.restore();
  ctx.restore();

  // Vignette overlay
  const vig = ctx.createRadialGradient(w / 2, h / 2, w * 0.25, w / 2, h / 2, w * 0.72);
  vig.addColorStop(0, "rgba(0,0,0,0)");
  vig.addColorStop(1, `rgba(0,0,0,${Math.max(0.2, 1 - ambient)})`);
  ctx.fillStyle = vig;
  ctx.fillRect(0, 0, w, h);

  // Draggable sun handle
  ctx.save();
  ctx.fillStyle = "rgba(251,191,36,0.2)";
  ctx.strokeStyle = "#fbbf24";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.arc(lx, ly, 16, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();
  ctx.fillStyle = "#fbbf24";
  ctx.font = "16px sans-serif";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText("☀", lx, ly + 1);
  ctx.restore();
}

// Render mini animated hero float cards
const floatCards = Array.from(document.querySelectorAll(".float-card"));
function drawFloatCard(el, t) {
  const c = el.querySelector("canvas");
  const g = c.getContext("2d");
  const w = c.width;
  const h = c.height;
  const kind = el.dataset.demo;
  g.fillStyle = "#12131a";
  g.fillRect(0, 0, w, h);

  if (kind === "polaroid") {
    g.save();
    g.translate(w * 0.56, h * 0.5);
    g.rotate(0.18 + Math.sin(t * 1.4) * 0.05);
    g.fillStyle = "#f5f2ea";
    g.fillRect(-34, -40, 68, 80);
    g.fillStyle = "#1e293b";
    g.fillRect(-28, -34, 56, 54);
    g.fillStyle = "#fbbf24";
    g.fillRect(-18, -26, 36, 6);
    g.restore();
  } else if (kind === "headline") {
    g.fillStyle = "#f7f6f1";
    g.font = "800 22px sans-serif";
    g.fillText("2007", 26, 66);
    g.fillStyle = "#dc2626";
    g.fillRect(88, 43, 82, 32);
    g.fillStyle = "#ffffff";
    g.fillText("OHIO", 98, 66);
  } else if (kind === "pie") {
    const sweep = ((t * 0.6) % 1) * Math.PI * 2;
    const cx = w * 0.55;
    const cy = h * 0.48;
    const slices = [[0.52, "#dc2626"], [0.28, "#2563eb"], [0.2, "#fbbf24"]];
    let a = -Math.PI / 2;
    slices.forEach(([f, col]) => {
      const span = f * sweep;
      g.fillStyle = col;
      g.beginPath();
      g.moveTo(cx, cy);
      g.arc(cx, cy, 34, a, a + span);
      g.closePath();
      g.fill();
      a += span;
    });
  } else if (kind === "lens") {
    g.fillStyle = "#262836";
    g.fillRect(30, 24, 160, 74);
    g.fillStyle = "#fbbf24";
    g.font = "700 18px sans-serif";
    g.fillText("PROOF", 62, 66);
    const lx = w * 0.5 + Math.sin(t * 1.5) * 32;
    g.strokeStyle = "#f7f6f1";
    g.lineWidth = 4;
    g.beginPath();
    g.arc(lx, 56, 22, 0, Math.PI * 2);
    g.stroke();
    g.beginPath();
    g.moveTo(lx + 15, 72);
    g.lineTo(lx + 34, 92);
    g.stroke();
  } else if (kind === "wobbly") {
    g.strokeStyle = "#fbbf24";
    g.lineWidth = 4;
    g.beginPath();
    for (let i = 0; i <= 24; i++) {
      const f = i / 24;
      const x = 30 + f * 160;
      const y = 62 + Math.sin(f * 10 + t * 5) * 12;
      if (i === 0) g.moveTo(x, y);
      else g.lineTo(x, y);
    }
    g.stroke();
  } else if (kind === "neon") {
    const gr = g.createLinearGradient(0, 0, 0, h);
    gr.addColorStop(0, "#050510");
    gr.addColorStop(1, "#2a0c4e");
    g.fillStyle = gr;
    g.fillRect(0, 0, w, h);
    g.strokeStyle = "#22d3ee";
    g.lineWidth = 2.5;
    g.strokeRect(42, 30, 136, 48);
    g.fillStyle = "#ec4899";
    g.font = "800 18px monospace";
    g.fillText("CYBER 2099", 54, 60);
  }
}

let last = performance.now();
function loop(now) {
  const dt = Math.min(0.05, (now - last) / 1000);
  last = now;
  if (playing) simTime += dt;
  drawStage(simTime);
  floatCards.forEach((el) => drawFloatCard(el, now / 1000));
  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
