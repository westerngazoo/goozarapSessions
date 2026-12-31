/* Trinchera, invierno de 2049: the first refuge scene (R-0055; engine split in SPEC-0061).
   Inserted by build.sh inside the engine's closure: it uses the engine's helpers directly. */
const SCENE = {
  slug: "trinchera",
  name: "Trinchera 2049",
  title: "Trinchera, invierno de 2049",
  subtitle: "Después de la singularidad. Afuera, las máquinas avanzan. Adentro, un gramófono toca la <em>Sinfonía blues n.º 1</em>, en el estilo de un clon maligno de Mozart y Hendrix. Todo lo que oyes se calcula en vivo: nada es una grabación.",
  cardLine: "Sinfonía blues n.º 1 · todo el sonido se calcula en vivo",
  aria: "Vista desde una trinchera de noche: lámpara y gramófono adentro, explosiones y máquinas en el horizonte",
  enterLabel: "Entrar a la trinchera",
  labels: {
    music: "Gramófono", chaos: "Caos exterior", wall: "Grosor del parapeto", hudMusic: "gramófono", quiet: "afuera · silencio tenso",
    outsideNote: "Primero ves el destello; el sonido llega después, a 343 m/s. El parapeto se come los agudos: por eso afuera suena lejos y opaco, y adentro cerca y nítido.",
  },
  defaults: { preset: "orquesta", chaos: 0.55, wall: 0.6 },
  /* The trench: earth and timber, short and dark, with close early reflections. */
  room: { rt: 0.4, seed: 21, early: [[7, -10], [11, -12], [17, -15], [23, -18]], lowpass: 3500, wet: 0.3 },
  field: { rt: 3.5, seed: 41 },
  buildWorld,
  onEnter(now) { nextOutside = now + 2.5; nextMissile = now + 4; nextStep = now + 1; },
  tickOutside: (now, c) => scheduleOutside(now, c),
  tickInside(now) { if (now >= nextDrip) { drip(now + 0.05); nextDrip = now + 8 + rand() * 22; } },
  drawWorld,
  sleep: { label: "Lámpara (para dormir)", paint: paintLamp },
};
const HORIZON = H * 0.52;
let skyBus, drone, nextDrip = 0;

/* Beds: the open sky above the trench, rain, and the machines' drone beyond the parapet. */
function buildWorld() {
  /* Nothing stands between you and what flies overhead: no parapet low-pass, highs kept for elevation cues. */
  skyBus = gain(1); const skyLP = filt("lowpass", 7000); skyBus.connect(skyLP); skyLP.connect(master);

  const rain = ctx.createBufferSource(); rain.buffer = colouredNoise("pink", 13.7, 5); rain.loop = true;
  const rainBP = filt("bandpass", 1200, 0.4), rainG = gain(0.12); rain.connect(rainBP); rainBP.connect(rainG); rainG.connect(master); rain.start();

  const droneA = ctx.createOscillator(), droneB = ctx.createOscillator(); droneA.type = droneB.type = "sawtooth";
  droneA.frequency.value = 55; droneB.frequency.value = 55.7;
  const droneLP = filt("lowpass", 240), droneG = gain(0.0), pan = ctx.createStereoPanner();
  droneA.connect(droneLP); droneB.connect(droneLP); droneLP.connect(droneG); droneG.connect(pan); pan.connect(outside);
  droneA.start(); droneB.start();
  const panLfo = ctx.createOscillator(), panDepth = gain(0.9); panLfo.frequency.value = 0.03; panLfo.connect(panDepth); panDepth.connect(pan.pan); panLfo.start();
  drone = droneG;
}

/* ---------- outside: the war ---------- */
let nextOutside = 0, nextStep = 0, nextMissile = 0;
/* Bombardments and lulls: the event rate changes every 1–4 minutes instead of a constant drizzle. */
let wave = 1, nextWave = 0;
const stepWalkers = [{ next: 0, base: 1.25, foot: 0, x: 0.3 }, { next: 0, base: 1.55, foot: 0, x: 0.72 }];
function scheduleOutside(now, c) {
  if (!nextWave) nextWave = now + 90;
  if (now >= nextWave) { wave = wave !== 1 ? 1 : (rand() < 0.5 ? 1.7 : 0.3); nextWave = now + 60 + rand() * 180; }
  drone.gain.setTargetAtTime(0.05 * c, now, 0.5);
  if (c > 0.02 && now >= nextOutside) {
    const kind = rand() < 0.62 ? "impacto" : "láser";
    const d = 300 + rand() * 2200, x = 0.08 + rand() * 0.84;
    const tVis = now + 0.05, tAud = tVis + d / SOUND_SPEED;
    visual.push({ kind, t: tVis, x, d, life: kind === "impacto" ? 2.4 : 0.6, seed: rand() });
    log.unshift({ kind, d, tAud }); log.length = Math.min(log.length, 6);
    if (kind === "impacto") explosion(tAud, d, x); else laser(tAud, d, x);
    nextOutside = now + (1.2 + rand() * 5) / ((0.3 + c * 1.4) * wave);
  }
  if (c > 0.05 && now >= nextMissile) { missile(now); nextMissile = now + (2 + rand() * 5) / ((0.3 + c * 1.6) * wave); }
  /* Two walkers on their own slightly uneven gaits, never locked to the music's tempo. */
  if (c > 0.15) for (const w of stepWalkers) if (now >= w.next) {
    robotStep(now + 0.3, 1400 + 600 * Math.sin(now * 0.07 + w.base), w.x + 0.1 * Math.sin(now * 0.02 + w.base), w.foot);
    w.foot ^= 1; w.next = now + w.base * (0.92 + rand() * 0.16);
  }
}
/* Missiles. Ours lob from the flank batteries behind the parapet onto the machines' line;
   theirs climb off the horizon and pass overhead, and some get shot down on the way. */
const SKYLINE_Y = HORIZON / H;
function pathAt(m, p) {
  const q = Math.pow(p, m.ease);
  return [m.x0 + (m.x1 - m.x0) * q, m.y0 + (m.y1 - m.y0) * q - m.arc * 4 * q * (1 - q)];
}
function missile(now) {
  const t0 = now + 0.05;
  if (rand() < 0.55) {
    const left = rand() < 0.5, x0 = left ? 0.03 + rand() * 0.15 : 0.82 + rand() * 0.15;
    const x1 = left ? 0.45 + rand() * 0.5 : 0.05 + rand() * 0.5, dur = 2.4 + rand() * 1.4, d = 900 + rand() * 1500;
    visual.push({ kind: "misil", side: "h", t: t0, life: dur, x0, y0: SKYLINE_Y - 0.02, x1, y1: SKYLINE_Y - 0.01, arc: 0.32 + rand() * 0.14, ease: 1 });
    visual.push({ kind: "impacto", t: t0 + dur, x: x1, d, life: 2.4, seed: rand() });
    rocketLaunch(t0, x0);
    const tAud = t0 + dur + d / SOUND_SPEED;
    explosion(tAud, d, x1);
    pushLog({ kind: "nuestro misil", d, tAud });
    return;
  }
  const x0 = 0.1 + rand() * 0.8, x1 = Math.min(1.1, Math.max(-0.1, x0 + (rand() - 0.5) * 0.9)), dur = 3 + rand() * 1.5;
  const m = { kind: "misil", side: "m", t: t0, life: dur, x0, y0: SKYLINE_Y - 0.06, x1, y1: -0.15, arc: 0.06, ease: 1.8 };
  visual.push(m);
  if (rand() < 0.4) {
    /* Intercepted at 60% of its flight, by an interceptor launched at 30%. */
    const hit = 0.6, [mx, my] = pathAt(m, hit), ti = t0 + dur * 0.3, tHit = t0 + dur * hit, xi = mx < 0.5 ? 0.06 : 0.94;
    m.life = dur * hit;
    visual.push({ kind: "misil", side: "h", t: ti, life: tHit - ti, x0: xi, y0: SKYLINE_Y - 0.02, x1: mx, y1: my, arc: 0.04, ease: 1 });
    visual.push({ kind: "airburst", t: tHit, x: mx, y: my, life: 1.3, d: 500 });
    rocketLaunch(ti, xi);
    flyover(t0, dur, x0, x1, tHit);
    const d = 450 + rand() * 300, tAud = tHit + d / SOUND_SPEED;
    explosion(tAud, d, mx);
    pushLog({ kind: "intercepción", d, tAud });
  } else {
    flyover(t0, dur, x0, x1, 0);
    pushLog({ kind: "misil enemigo", d: 50, tAud: t0 + dur });
  }
}
function rocketLaunch(t, x) {
  const pan = outTap(x, 1, 0.3), bp = filt("bandpass", 1400, 0.8), lp = filt("lowpass", 160), e = gain(0);
  bp.frequency.setValueAtTime(1400, t); bp.frequency.exponentialRampToValueAtTime(300, t + 2.5);
  e.gain.setValueAtTime(0, t); e.gain.linearRampToValueAtTime(0.45, t + 0.04); e.gain.setTargetAtTime(0, t + 0.15, 0.8);
  const n = noiseSrc(t, t + 4); n.connect(bp); n.connect(lp); bp.connect(e); lp.connect(e); e.connect(pan);
}
/* Enemy missile passing overhead: an HRTF panner moves it front → above → behind. Elevation cues live
   above 5 kHz, so it skips the parapet low-pass. Doppler on a tonal part, f·c/(c ∓ v) with v ≈ 150 m/s:
   about +10 semitones coming, −6 going. Loudest at the closest pass. At most 3 HRTF voices at once. */
let skyBusy = [];
function flyover(t, dur, x0, x1, cutAt) {
  const v = 150, tp = t + dur, end = cutAt || tp + 1.5;
  skyBusy = skyBusy.filter((e) => e > t);
  const p = ctx.createPanner(), hrtf = skyBusy.length < 3 && !!p.positionX;
  skyBusy.push(end);
  let out;
  if (hrtf) {
    p.panningModel = "HRTF"; p.distanceModel = "inverse"; p.refDistance = 25; p.rolloffFactor = 1;
    p.positionX.setValueAtTime((x0 - 0.5) * 400, t); p.positionX.linearRampToValueAtTime((x1 - 0.5) * 400, tp + 1.5);
    p.positionY.setValueAtTime(30, t); p.positionY.linearRampToValueAtTime(150, tp); p.positionY.linearRampToValueAtTime(60, tp + 1.5);
    p.positionZ.setValueAtTime(-v * dur, t); p.positionZ.linearRampToValueAtTime(0, tp); p.positionZ.linearRampToValueAtTime(v * 1.5, tp + 1.5);
    out = p;
  } else { out = panAt(x0); out.pan.linearRampToValueAtTime(clampPan(x1), tp); }
  out.connect(skyBus);
  const e = gain(0);
  if (hrtf) { e.gain.setValueAtTime(0, t); e.gain.linearRampToValueAtTime(2.2, t + 0.6); }
  else { e.gain.setValueAtTime(0.0001, t); e.gain.exponentialRampToValueAtTime(0.4, tp); }
  if (cutAt) e.gain.setTargetAtTime(0, cutAt, 0.03); else e.gain.setTargetAtTime(0, tp + 0.3, 0.5);
  e.connect(out);
  const n = noiseSrc(t, end + 1), bp = filt("bandpass", 1000, 0.7); n.connect(bp); bp.connect(e);
  const f0 = 300, tone = osc("sawtooth", f0 * 343 / (343 - v), t, end + 1), tlp = filt("lowpass", 2500), tg = gain(0.25);
  tone.frequency.setTargetAtTime(f0 * 343 / (343 + v), tp - 0.1, 0.12);
  tone.connect(tlp); tlp.connect(tg); tg.connect(e);
}
function explosion(t, d, x) {
  const level = distanceGain(d), tGround = t - d / SOUND_SPEED + d / 1500, tap = outTap(x, level, 0.25);
  const n = noiseSrc(t, t + 3), lp = filt("lowpass", 300 + 2200 * Math.exp(-d / 900)), e = gain(0);
  n.connect(lp); lp.connect(e); e.connect(tap);
  /* Softer attack, softer still with distance: a near-instant attack is what triggers a startle. */
  e.gain.setValueAtTime(0, t); e.gain.linearRampToValueAtTime(0.9, t + 0.02 + d / 40000); e.gain.setTargetAtTime(0, t + 0.06, 0.5);
  if (d > 1200) {
    const nw = ctx.createBufferSource(), ng = gain(0.6); nw.buffer = nwave(); nw.connect(ng); ng.connect(tap); nw.start(t);
    const rb = noiseSrc(t, t + 5), rlp = filt("lowpass", 150), rg = gain(0), curve = new Float32Array(16);
    for (let i = 0; i < 16; i++) curve[i] = 0.5 * (1 - i / 15) * (0.4 + 0.6 * rand());
    rg.gain.setValueCurveAtTime(curve, t + 0.05, 2 + rand() * 2); rb.connect(rlp); rlp.connect(rg); rg.connect(tap);
  }
  /* Ground-borne thump and shake arrive before the airborne boom (≈1500 m/s through soil vs 343 in air). */
  const thump = osc("sine", 70, tGround, tGround + 2), te = gain(0), thp = filt("highpass", 30);
  thump.frequency.setValueAtTime(70, tGround); thump.frequency.exponentialRampToValueAtTime(28, tGround + 0.9);
  thump.connect(thp); thp.connect(te); te.connect(master);
  te.gain.setValueAtTime(0, tGround); te.gain.linearRampToValueAtTime(0.2 * level, tGround + 0.03); te.gain.setTargetAtTime(0, tGround + 0.08, 0.35);
  if (d < 700) debris(tGround + 0.15, (700 - d) / 700);
  /* Shallow duck: the record dips under a blast but never stops (owner feedback). */
  duckGain.gain.setTargetAtTime(1 - 0.25 * level, t, 0.05);
  duckGain.gain.setTargetAtTime(1, t + 0.35, 0.5);
  visual.push({ kind: "shake", t: tGround, life: 0.5, amp: 6 * level });
}
function laser(t, d, x) {
  const tap = outTap(x, distanceGain(d) * 0.5, 0.12), shots = 3 + Math.floor(rand() * 4);
  for (let i = 0; i < shots; i++) {
    const s0 = t + i * (0.09 + rand() * 0.07), o = osc("square", 2600, s0, s0 + 0.4), bp = filt("bandpass", 1400, 2), e = env(s0, 0.02, 0.25, 0.005, 0.07);
    o.frequency.setValueAtTime(2600, s0); o.frequency.exponentialRampToValueAtTime(260, s0 + 0.22);
    o.connect(bp); bp.connect(e); e.connect(tap);
  }
}
/* A robot step: alternating feet at different pitches, a body thump, then the hydraulic hiss of the leg resetting. */
function robotStep(t, d, x, foot) {
  const tap = outTap(x, distanceGain(d) * 0.8, 0.2), f = (foot ? 600 : 800) * (0.85 + rand() * 0.5);
  const n = noiseSrc(t, t + 0.4), bp = filt("bandpass", f, 6), e = env(t, 0.01, 0.5, 0.003, 0.06); n.connect(bp); bp.connect(e); e.connect(tap);
  const th = osc("sine", 55 + rand() * 15, t, t + 0.6), te = env(t, 0.03, 0.5, 0.01, 0.1); th.connect(te); te.connect(tap);
  const hs = t + 0.12, hn = noiseSrc(hs, hs + 0.6), hhp = filt("highpass", 3000), he = env(hs, 0.12, 0.05, 0.04, 0.08); hn.connect(hhp); hhp.connect(he); he.connect(tap);
}

/* ---------- picture ---------- */
const pr = rng(4), skyline = [], walkers = [], drops = [];
for (let x = 0; x < W; x += 18 + pr() * 40) skyline.push([x, HORIZON - 20 - pr() * 90, 14 + pr() * 40, pr() < 0.3]);
for (let i = 0; i < 4; i++) walkers.push({ x: 0.15 + i * 0.22 + pr() * 0.05, s: 0.6 + pr() * 0.6 });
for (let i = 0; i < 220; i++) drops.push([pr() * W, pr() * H, 6 + pr() * 10]);

function drawWorld(g, t) {
  let flash = 0, flashX = 0.5;
  for (const v of visual) if ((v.kind === "impacto" || v.kind === "láser" || v.kind === "airburst") && t >= v.t && t < v.t + v.life) {
    const k = 1 - (t - v.t) / v.life, f = (v.kind === "láser" ? 0.35 : 1) * k * k * Math.min(1, 900 / v.d);
    if (f > flash) { flash = f; flashX = v.x; }
  }
  const sky = g.createLinearGradient(0, 0, 0, HORIZON);
  sky.addColorStop(0, `rgb(${10 + flash * 60},${12 + flash * 30},${16 + flash * 10})`);
  sky.addColorStop(1, `rgb(${28 + flash * 180},${24 + flash * 90},${26 + flash * 30})`);
  g.fillStyle = sky; g.fillRect(-20, -20, W + 40, HORIZON + 20);

  for (const v of visual) if (v.kind === "impacto" && t >= v.t && t < v.t + v.life) {
    const age = t - v.t, x = v.x * W, r = 30 + age * 60, a = Math.max(0, 1 - age / v.life) * Math.min(1, 1200 / v.d);
    const grad = g.createRadialGradient(x, HORIZON - 10, 0, x, HORIZON - 10, r * 2.2);
    grad.addColorStop(0, `rgba(255,190,90,${0.9 * a})`); grad.addColorStop(0.4, `rgba(220,90,40,${0.5 * a})`); grad.addColorStop(1, "rgba(0,0,0,0)");
    g.fillStyle = grad; g.fillRect(x - r * 2.5, HORIZON - r * 2.5, r * 5, r * 3);
    g.fillStyle = `rgba(40,36,34,${0.6 * a})`; g.beginPath(); g.arc(x + Math.sin(age) * 10, HORIZON - 30 - age * 40, 20 + age * 30, 0, Math.PI * 2); g.fill();
  }
  for (const v of visual) if (v.kind === "láser" && t >= v.t && t < v.t + v.life) {
    const a = 1 - (t - v.t) / v.life, x = v.x * W;
    g.strokeStyle = `rgba(224,70,58,${a})`; g.lineWidth = 2;
    for (let i = 0; i < 3; i++) { g.beginPath(); g.moveTo(x + i * 14, HORIZON - 70 - i * 6); g.lineTo(x - 120 + v.seed * 240 + i * 30, HORIZON + 4); g.stroke(); }
  }

  g.fillStyle = `rgb(${14 + flash * 30},${14 + flash * 20},${16 + flash * 14})`;
  for (const [x, y, w, broken] of skyline) { g.fillRect(x, y, w, HORIZON - y); if (broken) { g.clearRect(x + w * 0.3, y - 1, w * 0.3, 12); } }

  walkers.forEach((wk, i) => {
    const x = ((wk.x + t * 0.004 * (i % 2 ? 1 : -1)) % 1 + 1) % 1 * W, s = 38 * wk.s, by = HORIZON + 2, step = Math.sin(t * 3 + i) * 4;
    g.fillStyle = `rgb(${8 + flash * 40},${8 + flash * 25},${10 + flash * 20})`;
    g.fillRect(x - s * 0.5, by - s * 2.4, s, s * 0.8);
    g.fillRect(x - s * 0.35 + step, by - s * 1.6, s * 0.18, s * 1.6); g.fillRect(x + s * 0.17 - step, by - s * 1.6, s * 0.18, s * 1.6);
    const eye = 0.6 + 0.4 * Math.sin(t * 2 + i);
    g.fillStyle = `rgba(224,70,58,${eye})`; g.fillRect(x - s * 0.25, by - s * 2.15, s * 0.5, s * 0.12);
  });
  const dx = ((t * 0.02) % 1.4 - 0.2) * W, dy = HORIZON * 0.35 + Math.sin(t * 0.5) * 20;
  if (Math.floor(t * 2) % 2 === 0) { g.fillStyle = "rgba(224,70,58,0.9)"; g.beginPath(); g.arc(dx, dy, 3, 0, Math.PI * 2); g.fill(); }
  g.fillStyle = "rgba(111,195,201,0.06)"; g.beginPath(); g.moveTo(dx, dy); g.lineTo(dx - 90, HORIZON); g.lineTo(dx + 90, HORIZON); g.closePath(); g.fill();

  for (const v of visual) if (v.kind === "misil" && t >= v.t && t < v.t + v.life) {
    const p = (t - v.t) / v.life, human = v.side === "h";
    g.lineCap = "round";
    for (let i = 0; i < 14; i++) {
      const a = Math.max(0, p - 0.012 * (i + 1)), b = Math.max(0, p - 0.012 * i);
      const [ax, ay] = pathAt(v, a), [bx, by] = pathAt(v, b);
      g.strokeStyle = `rgba(200,200,200,${0.35 * (1 - i / 14)})`; g.lineWidth = (human ? 3 : 2 + 4 * Math.pow(p, 1.8)) * (1 - i / 20);
      g.beginPath(); g.moveTo(ax * W, ay * H); g.lineTo(bx * W, by * H); g.stroke();
    }
    const [hx, hy] = pathAt(v, p), size = human ? 3.5 - 1.5 * p : 2 + 6 * Math.pow(p, 1.8);
    const glow = g.createRadialGradient(hx * W, hy * H, 0, hx * W, hy * H, size * 4);
    glow.addColorStop(0, human ? "rgba(255,240,200,1)" : "rgba(255,120,100,1)"); glow.addColorStop(1, "rgba(0,0,0,0)");
    g.fillStyle = glow; g.beginPath(); g.arc(hx * W, hy * H, size * 4, 0, Math.PI * 2); g.fill();
  }
  for (const v of visual) if (v.kind === "airburst" && t >= v.t && t < v.t + v.life) {
    const age = t - v.t, a = 1 - age / v.life, r = 20 + age * 90, x = v.x * W, y = v.y * H;
    const burst = g.createRadialGradient(x, y, 0, x, y, r);
    burst.addColorStop(0, `rgba(255,230,170,${a})`); burst.addColorStop(0.5, `rgba(230,120,50,${0.5 * a})`); burst.addColorStop(1, "rgba(0,0,0,0)");
    g.fillStyle = burst; g.beginPath(); g.arc(x, y, r, 0, Math.PI * 2); g.fill();
  }

  g.fillStyle = "#17140f"; g.beginPath(); g.moveTo(-20, HORIZON - 6);
  for (let x = -20; x <= W + 20; x += 40) g.quadraticCurveTo(x + 20, HORIZON - 34 - (x * 7 % 13), x + 40, HORIZON - 8);
  g.lineTo(W + 20, H + 20); g.lineTo(-20, H + 20); g.closePath(); g.fill();
  g.fillStyle = "#211c15";
  for (let x = -10; x < W; x += 92) { g.beginPath(); g.ellipse(x + 46, HORIZON - 16, 48, 16, 0, 0, Math.PI * 2); g.fill(); }

  const lampX = W * 0.18, lampY = H * 0.62, flick = 0.85 + 0.15 * Math.sin(t * 13) * Math.sin(t * 7.3);
  const glow = g.createRadialGradient(lampX, lampY, 4, lampX, lampY, 420 * flick);
  glow.addColorStop(0, `rgba(232,162,58,${0.55 * flick})`); glow.addColorStop(1, "rgba(232,162,58,0)");
  g.fillStyle = glow; g.fillRect(0, HORIZON, W, H - HORIZON);
  g.fillStyle = "#3a2a18"; for (let x = 0; x < W; x += 140) g.fillRect(x, HORIZON + 10, 14, H);
  g.fillStyle = `rgba(255,214,140,${flick})`; g.fillRect(lampX - 6, lampY - 14, 12, 18);
  g.strokeStyle = "#1a1510"; g.lineWidth = 3; g.strokeRect(lampX - 9, lampY - 18, 18, 26);

  drawGramophone(g, W * 0.74, H * 0.86, t);

  if (!reduceMotion) {
    g.strokeStyle = "rgba(170,180,190,0.22)"; g.lineWidth = 1;
    for (const d of drops) { d[1] += d[2]; if (d[1] > H) { d[1] = -10; d[0] = Math.random() * W; } g.beginPath(); g.moveTo(d[0], d[1]); g.lineTo(d[0] - 2, d[1] + d[2]); g.stroke(); }
  }
}

/* Sleep mode (engine, SPEC-0062): the trench's oil lamp, a steadier flame than a fire. */
function paintLamp(g, w, h, t, level, amber) {
  const m = Math.min(w, h), cx = w * 0.5, cy = h * 0.55, flick = 0.9 + 0.06 * Math.sin(t * 0.9) + 0.04 * Math.sin(t * 2.3 + 1);
  const L = level * flick, R = Math.max(w, h) * 0.9;
  const glow = g.createRadialGradient(cx, cy, 0, cx, cy, R);
  glow.addColorStop(0, amber(L * 0.9, 0.45)); glow.addColorStop(0.4, amber(L * 0.35, 0.38)); glow.addColorStop(1, amber(0, 0.3));
  g.fillStyle = glow; g.fillRect(0, 0, w, h);
  const fh = m * 0.16 * (0.95 + 0.05 * Math.sin(t * 1.7)), fw = m * 0.045, sway = m * 0.004 * Math.sin(t * 1.1), core = Math.min(1, L * 2.2);
  const fl = g.createLinearGradient(cx, cy + fh * 0.3, cx, cy - fh);
  fl.addColorStop(0, amber(core, 0.6, 0.95)); fl.addColorStop(1, amber(core, 0.5, 0));
  g.fillStyle = fl; g.beginPath(); g.moveTo(cx - fw, cy + fh * 0.3);
  g.quadraticCurveTo(cx - fw * 1.1 + sway, cy - fh * 0.4, cx + sway * 2, cy - fh); g.quadraticCurveTo(cx + fw * 1.1 + sway, cy - fh * 0.4, cx + fw, cy + fh * 0.3);
  g.closePath(); g.fill();
}

/* ---------- the cockpit deck (R-0071 / SPEC-0071): this scene's controls, declared as data (shared shape in cockpit/refuge.js) ----------
   Each control names the old element it drives (`legacy`), so audio and drawing are unchanged. Runs after the engine has set its defaults. */
setTimeout(() => mountCockpit({
  doc: document, storage: browserStorage(), afterEl: document.querySelector(".frame"),
  config: refugeConfig({ scene: SCENE.slug, labels: SCENE.labels, sleepLabel: SCENE.sleep.label }),
}), 0);
