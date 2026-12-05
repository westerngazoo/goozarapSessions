/* Cueva, cretácico tardío: the second refuge scene (R-0061 / SPEC-0061).
   Inserted by build.sh inside the engine's closure: it uses the engine's helpers directly
   (ctx, gain, filt, osc, env, noiseSrc, outTap, drip, debris, visual, log, rand, …). */
const SCENE = {
  slug: "cueva",
  name: "Cueva cretácica",
  title: "Cueva, cretácico tardío",
  subtitle: "Una noche de tormenta, hace 68 millones de años. Afuera pasan los dinosaurios. Adentro, junto al fuego, el gramófono de un viajero en el tiempo toca la <em>Sinfonía blues n.º 1</em>. Todo lo que oyes y ves se calcula en vivo: nada es una grabación.",
  cardLine: "Sinfonía blues n.º 1 · todo el sonido se calcula en vivo",
  aria: "Vista desde el fondo de una cueva de noche: fogata y gramófono adentro; afuera, tormenta, volcán y siluetas de dinosaurios que pasan",
  enterLabel: "Entrar a la cueva",
  labels: {
    music: "Gramófono", chaos: "Vida afuera", wall: "Profundidad en la cueva", hudMusic: "gramófono", quiet: "afuera · lluvia y selva",
    outsideNote: "Primero ves el relámpago; el trueno llega después, a 343 m/s: cuenta los segundos y divide entre tres para saber a cuántos kilómetros cayó. Las pisadas también llegan tarde. Desde el fondo de la cueva, la roca se come los agudos.",
  },
  defaults: { preset: "sueno", chaos: 0.5, wall: 0.55 },
  /* A deep limestone cave: long reverb, early reflections from the near walls. */
  room: { rt: 2.4, seed: 61, early: [[9, -8], [15, -10], [23, -13], [34, -16]], lowpass: 4500, wet: 0.35 },
  field: { rt: 4.0, seed: 71 },
  scopeAt: [32, 32],                          /* in videos, the Fourier view goes top left: the fire is bottom left */
  buildWorld,
  onEnter(now) { nextBolt = now + 6; nextAnimal = now + 1.5; nextVisit = now + 240 + rand() * 180; nextWeather = now + 150 + rand() * 150; nextDrop = now + 3; nextPop = now + 0.5; nextFrog = now + 4; lastTick = now; },
  tickOutside,
  tickInside,
  drawWorld,
};

/* ---------- geometry: the cave mouth, the outside ground, depth ---------- */
const GROUND_FAR = 452;                       /* the outside horizon, in canvas pixels */
const groundY = (d) => GROUND_FAR + 6200 / d; /* where an animal at d metres stands */
const scaleAt = (d) => 1100 / d;              /* pixels per metre at d metres */
const MOUTH_X0 = 320, MOUTH_X1 = 990, MOUTH_FLOOR = 585;
const cr = rng(61);
const MOUTH = [[330, 585], [318, 470], [338, 350], [380, 250], [450, 175], [545, 128], [650, 112], [760, 120], [850, 160], [920, 230], [962, 330], [985, 450], [978, 585]]
  .map(([x, y], i, a) => (i === 0 || i === a.length - 1) ? [x, y] : [x + (cr() - 0.5) * 18, y + (cr() - 0.5) * 18]);
function mouthPath(p) {
  p.moveTo(MOUTH[0][0], MOUTH[0][1]);
  for (let i = 1; i < MOUTH.length - 1; i++) {
    const [x, y] = MOUTH[i], [nx, ny] = MOUTH[i + 1];
    p.quadraticCurveTo(x, y, (x + nx) / 2, (y + ny) / 2);
  }
  p.lineTo(MOUTH[MOUTH.length - 1][0], MOUTH[MOUTH.length - 1][1]); p.closePath();
}
/* Inside the cave everything is drawn once at load: stalactites, boulders, wall shading. */
const STALACTITES = Array.from({ length: 26 }, (_, i) => ({ x: 20 + i * 48 + cr() * 30, len: 25 + cr() * 90, w: 8 + cr() * 18 }));
const BOULDERS = Array.from({ length: 7 }, (_, i) => ({ x: 60 + i * 190 + cr() * 60, r: 30 + cr() * 50 }));
const DRIP_SPOTS = [0.12, 0.47, 0.88].map((k) => STALACTITES[Math.floor(k * (STALACTITES.length - 1))]);
const STARS = Array.from({ length: 140 }, () => [MOUTH_X0 + cr() * (MOUTH_X1 - MOUTH_X0), 110 + cr() * 320, cr()]);
const RIDGE = Array.from({ length: 30 }, (_, i) => [MOUTH_X0 - 40 + i * 26, GROUND_FAR - 12 - cr() * 26]);
const PLANTS = Array.from({ length: 16 }, () => {
  const d = 70 + cr() * 600;
  return { kind: cr() < 0.55 ? "cycad" : "fern", x: MOUTH_X0 - 30 + cr() * (MOUTH_X1 - MOUTH_X0 + 60), d, h: 3 + cr() * 4, seed: cr() * 6 };
});
const RAIN = Array.from({ length: 160 }, () => [MOUTH_X0 + cr() * (MOUTH_X1 - MOUTH_X0), 100 + cr() * 500, 9 + cr() * 9]);
const FIRE_X = W * 0.27, FIRE_Y = H * 0.88, GRAM_X = W * 0.8, GRAM_Y = H * 0.86;

/* ---------- state ---------- */
let nextBolt = 0, nextAnimal = 0, nextVisit = 0, nextWeather = 0, nextDrop = 0, nextPop = 0, nextFrog = 0, lastTick = 0;
let storm = 0.6, stormTarget = 1;             /* 0 calm … 1 storm, eased */
let rainGain, insectGain, fireRoar, firePan;
const animals = [];
const pops = [];                               /* fire pops: the light and the crackle share them */

/* The fire's brightness, 0..1, smooth (under 1 Hz) plus the glow after each pop. Drives the picture,
   the crackle's roar level and fire mode, so light and sound flicker together. */
function fireLevel(t) {
  let l = 0.78 + 0.08 * Math.sin(2 * Math.PI * 0.23 * t) + 0.05 * Math.sin(2 * Math.PI * 0.61 * t + 1.3) + 0.03 * Math.sin(2 * Math.PI * 0.97 * t + 0.4);
  for (const p of pops) if (t >= p.t) l += p.a * Math.exp(-(t - p.t) / 0.45);
  return Math.min(1, l);
}

/* ---------- beds: rain at the mouth, insects and frogs in calm weather, the fire ---------- */
function buildWorld() {
  const rain = ctx.createBufferSource(); rain.buffer = colouredNoise("pink", 13.7, 5); rain.loop = true;
  const rainBP = filt("bandpass", 1500, 0.35); rainGain = gain(0.1);
  /* Rain falls at the mouth: it passes the wall's low-pass, and the cave echoes it. */
  rain.connect(rainBP); rainBP.connect(rainGain); rainGain.connect(outside); rainGain.connect(roomVerb); rain.start();

  /* Insects: a 5 kHz noise band, pulsed in chirps at about 30 Hz by a squared LFO. */
  const ins = ctx.createBufferSource(); ins.buffer = colouredNoise("white", 10, 77); ins.loop = true;
  const insBP = filt("bandpass", 5200, 6), chirp = gain(0), lfo = osc("square", 31, ctx.currentTime, 1e9), lfoG = gain(0.5);
  const slow = osc("sine", 0.35, ctx.currentTime, 1e9), slowG = gain(0.5); insectGain = gain(0);
  lfo.connect(lfoG); lfoG.connect(chirp.gain); slow.connect(slowG); slowG.connect(chirp.gain);
  ins.connect(insBP); insBP.connect(chirp); chirp.connect(insectGain); insectGain.connect(outTap(0.6, 1, 0.3)); ins.start();

  /* The fire: a low brown-noise roar following fireLevel, and a crackle bed of sparse clicks. */
  const roar = ctx.createBufferSource(); roar.buffer = colouredNoise("brown", 10, 333); roar.loop = true;
  const roarLP = filt("lowpass", 420); firePan = ctx.createStereoPanner(); fireRoar = gain(0.25); firePan.pan.value = (FIRE_X / W) * 2 - 1;
  roar.connect(roarLP); roarLP.connect(fireRoar); fireRoar.connect(firePan); firePan.connect(master); firePan.connect(roomVerb); roar.start();
  const cr2 = ctx.createBufferSource(); cr2.buffer = crackleBed(); cr2.loop = true;
  const crBP = filt("bandpass", 3500, 0.7), crG = gain(0.5);
  cr2.connect(crBP); crBP.connect(crG); crG.connect(firePan); cr2.start();
}
/* 9.3 s of small fire clicks (resin cells bursting): exponentially decaying impulses at random. */
function crackleBed() {
  const sr = ctx.sampleRate, n = Math.floor(sr * 9.3), b = ctx.createBuffer(1, n, sr), d = b.getChannelData(0), r = rng(91);
  for (let i = 0; i < n; i++) if (r() < 0.0009) {
    const a = 0.25 * Math.pow(r(), 3), len = Math.floor(sr * (0.002 + r() * 0.006));
    for (let k = 0; k < len && i + k < n; k++) d[i + k] += a * (r() * 2 - 1) * Math.exp(-k / (len / 4));
  }
  return b;
}
/* A pop: a louder crack and a little burst of light. */
function firePop(t, a) {
  const n = noiseSrc(t, t + 0.2), bp = filt("bandpass", 1800 + rand() * 2500, 1.2), e = env(t, 0.004, 0.18 * a, 0.001, 0.03);
  n.connect(bp); bp.connect(e); e.connect(firePan);
  pops.push({ t, a: 0.1 + 0.12 * a });
}

/* ---------- outside sounds: all through outTap (pan, distance, wall, field reverb) ---------- */
/* Thunder: the crack of a near strike, then the rumble; further strikes are darker (air absorbs
   highs) and longer (the bolt is kilometres long, so its parts arrive over seconds). */
function thunder(t, d, x) {
  const level = Math.min(1, 1800 / d), tap = outTap(x, level, 0.45), dur = 1 + d / 1000;
  if (d < 2000) {
    const n = noiseSrc(t, t + 0.6), hp = filt("highpass", 1800), e = env(t, 0.02, 0.5 * (1 - d / 2000), 0.006, 0.12);
    n.connect(hp); hp.connect(e); e.connect(tap);
  }
  const rb = noiseSrc(t, t + dur + 3), lp = filt("lowpass", 120 + 1400 * Math.exp(-d / 1800)), rg = gain(0), curve = new Float32Array(24);
  for (let i = 0; i < 24; i++) curve[i] = 0.75 * Math.pow(1 - i / 23, 1.3) * (0.35 + 0.65 * rand());
  curve[0] = 0;
  rg.gain.setValueCurveAtTime(curve, t, dur); rb.connect(lp); lp.connect(rg); rg.connect(tap);
  if (d < 1500) groundThump(t - d / SOUND_SPEED + d / 1500, 0.6 * (1 - d / 1500), 55);
  /* The record dips a little under a near strike and comes straight back (at most −2 dB). */
  duckGain.gain.setTargetAtTime(1 - 0.2 * Math.min(1, 700 / d), t, 0.05);
  duckGain.gain.setTargetAtTime(1, t + 0.4, 0.6);
}
/* Felt through the floor before it is heard: a low sine sweep straight to the room, and a shake. */
function groundThump(t, k, f) {
  const th = osc("sine", f, t, t + 1.5), te = gain(0), thp = filt("highpass", 25);
  th.frequency.setValueAtTime(f, t); th.frequency.exponentialRampToValueAtTime(f * 0.45, t + 0.7);
  th.connect(thp); thp.connect(te); te.connect(master);
  te.gain.setValueAtTime(0, t); te.gain.linearRampToValueAtTime(0.18 * k, t + 0.03); te.gain.setTargetAtTime(0, t + 0.06, 0.3);
  visual.push({ kind: "shake", t, life: 0.45, amp: 5 * k });
}
/* A footstep: mass decides weight and pitch; distance decides level and how late it arrives. */
function footstep(t, d, x, mass) {
  const level = mass * Math.min(1, 140 / d), tap = outTap(x, level, 0.25), f = 48 - 14 * mass;
  const th = osc("sine", f, t, t + 0.8), te = env(t, 0.04, 0.9, 0.012, 0.16);
  th.frequency.setValueAtTime(f, t); th.frequency.exponentialRampToValueAtTime(f * 0.55, t + 0.3); th.connect(te); te.connect(tap);
  const n = noiseSrc(t, t + 0.4), lp = filt("lowpass", 260), ne = env(t, 0.03, 0.35, 0.006, 0.08); n.connect(lp); lp.connect(ne); ne.connect(tap);
  if (d < 120) groundThump(t - d / SOUND_SPEED + d / 1500, mass * (1 - d / 120), 40);
}
/* Calls. Nobody has heard a dinosaur: these follow the anatomy (a closed-mouth rumble for the
   tyrannosaur, a resonating crest for the hadrosaur), which is artistic licence. */
function trexCall(t, d, x, growl) {
  const level = (growl ? 0.35 : 0.6) * Math.min(1, 220 / d), tap = outTap(x, level, 0.35), dur = growl ? 1.6 : 2.6;
  const src = osc("sawtooth", growl ? 48 : 62, t, t + dur + 1.5); src.frequency.setTargetAtTime(growl ? 40 : 42, t + 0.3, dur / 2);
  const n = noiseSrc(t, t + dur + 1.5), nG = gain(0.6), trem = osc("sine", growl ? 23 : 17, t, t + dur + 1.5), tremG = gain(0.35), body = gain(0.65);
  trem.connect(tremG); tremG.connect(body.gain); src.connect(body); n.connect(nG); nG.connect(body);
  const e = env(t, dur, 1, 0.35, 0.5); /* soft attack: no startle */
  for (const [f, q, g0] of [[250, 4, 1], [600, 5, 0.7], [1400, 6, 0.35]]) { const bp = filt("bandpass", f, q), bg = gain(g0); body.connect(bp); bp.connect(bg); bg.connect(e); }
  e.connect(tap);
}
function honk(t, d, x) {
  const tap = outTap(x, 0.5 * Math.min(1, 200 / d), 0.35);
  for (let i = 0; i < 2; i++) {
    const s0 = t + i * (0.7 + rand() * 0.3), f = 120 + rand() * 50, o = osc("sawtooth", f, s0, s0 + 1.4);
    o.frequency.setValueAtTime(f, s0); o.frequency.linearRampToValueAtTime(f * 1.12, s0 + 0.15); o.frequency.setTargetAtTime(f * 0.92, s0 + 0.3, 0.3);
    const bp = filt("bandpass", 520, 3), lp = filt("lowpass", 1400), e = env(s0, 0.55, 0.9, 0.08, 0.18);
    o.connect(bp); bp.connect(lp); lp.connect(e); e.connect(tap);
  }
}
function screech(t, d, x) {
  const tap = outTap(x, 0.35 * Math.min(1, 300 / d), 0.3), f = 2100 + rand() * 700, o = osc("sine", f, t, t + 0.8);
  const m = osc("sine", 85 + rand() * 30, t, t + 0.8), mg = gain(f * 0.25); m.connect(mg); mg.connect(o.frequency);
  o.frequency.setValueAtTime(f, t); o.frequency.exponentialRampToValueAtTime(f * 0.6, t + 0.5);
  const e = env(t, 0.35, 0.5, 0.03, 0.1); o.connect(e); e.connect(tap);
}
function groan(t, d, x) {
  const tap = outTap(x, 0.6 * Math.min(1, 250 / d), 0.3), o = osc("sine", 36 + rand() * 8, t, t + 4.5), am = osc("sine", 2.6, t, t + 4.5), amG = gain(0.4), body = gain(0.6);
  am.connect(amG); amG.connect(body.gain); o.connect(body);
  const n = noiseSrc(t, t + 4.5), lp = filt("lowpass", 180), ng = gain(0.4); n.connect(lp); lp.connect(ng); ng.connect(body);
  const e = env(t, 2.8, 0.9, 0.7, 0.6); body.connect(e); e.connect(tap);
}
function frog(t) {
  const x = 0.15 + rand() * 0.7, tap = outTap(x, 0.12, 0.3), f = 320 + rand() * 450, pulses = 2 + Math.floor(rand() * 4);
  for (let i = 0; i < pulses; i++) {
    const s0 = t + i * 0.09, o = osc("triangle", f, s0, s0 + 0.12), e = env(s0, 0.04, 0.5, 0.005, 0.02);
    o.frequency.setValueAtTime(f * 0.9, s0); o.frequency.linearRampToValueAtTime(f, s0 + 0.03); o.connect(e); e.connect(tap);
  }
}

/* ---------- animals: each a function of time, so the picture and the sound agree ---------- */
const KINDS = {
  sauropodo: { name: "braquiosaurio", speed: 1.1, stride: 3.6, legs: [0, 0.25, 0.5, 0.75], mass: 1, call: [22, 40] },
  tiranosaurio: { name: "tiranosaurio", speed: 1.7, stride: 3.0, legs: [0, 0.5], mass: 0.75, call: [0, 0] },
  hadrosaurios: { name: "hadrosaurios", speed: 1.4, stride: 2.2, legs: [0, 0.5], mass: 0.35, call: [7, 20] },
  pterosaurios: { name: "pterosaurios", speed: 9, stride: 1, legs: [], mass: 0, call: [5, 14] },
};
/* Metres walked by time t, along a plan of [start, end, moving, mode] segments. */
function walked(a, t) {
  let m = 0;
  for (const [s, e, moving] of a.plan) { if (t <= s) break; if (moving) m += (Math.min(t, e) - s) * a.speed; }
  return m;
}
function segmentAt(a, t) { for (const sg of a.plan) if (t >= sg[0] && t < sg[1]) return sg; return a.plan[a.plan.length - 1]; }
function animalX(a, t) { return a.x0 + a.dir * walked(a, t) * a.s; }
function spawn(now, kind, opts = {}) {
  const k = KINDS[kind], dir = rand() < 0.5 ? 1 : -1;
  const d = opts.d || (kind === "pterosaurios" ? 250 + rand() * 500 : 80 + rand() * (kind === "sauropodo" ? 700 : 450));
  /* Start just hidden behind the rock edge, so it walks into view at once. */
  const s = scaleAt(d), off = (kind === "sauropodo" ? 15 : 8) * s + 20, span = (MOUTH_X1 - MOUTH_X0) + 2 * off, x0 = dir > 0 ? MOUTH_X0 - off : MOUTH_X1 + off;
  const tCross = span / (k.speed * s);
  const plan = [];
  if (kind === "tiranosaurio") {
    /* It stalks: walks, stops to sniff (or roar), walks on. */
    const tStop = now + tCross * (0.3 + rand() * 0.25), stopLen = opts.visit ? 9 : 4 + rand() * 4;
    plan.push([now, tStop, true], [tStop, tStop + stopLen, false, opts.visit ? "growl" : (rand() < 0.6 ? "roar" : "sniff")], [tStop + stopLen, tStop + stopLen + tCross * 1.2, true]);
  } else plan.push([now, now + tCross * 1.3, true]);
  const a = { kind, k, d, s, dir, x0, speed: k.speed * (0.85 + rand() * 0.3), plan, born: now, end: plan[plan.length - 1][1], nextCall: now + 3 + rand() * 6, called: false, visit: !!opts.visit, seed: rand() * 10,
    herd: kind === "hadrosaurios" ? Array.from({ length: 3 + Math.floor(rand() * 4) }, (_, i) => ({ dx: -i * (6 + rand() * 5), dd: (rand() - 0.5) * 30, ph: rand(), graze: rand() < 0.4 })) : [{ dx: 0, dd: 0, ph: 0, graze: false }],
    alt: kind === "pterosaurios" ? 150 + rand() * 170 : 0 };
  if (kind === "pterosaurios") a.herd = Array.from({ length: 1 + Math.floor(rand() * 3) }, (_, i) => ({ dx: -i * (12 + rand() * 10), dd: (rand() - 0.5) * 80, ph: rand(), dy: (rand() - 0.5) * 40 }));
  animals.push(a);
  return a;
}
const xNorm = (px) => Math.max(0, Math.min(1, (px - MOUTH_X0) / (MOUTH_X1 - MOUTH_X0)));
function updateAnimal(a, prev, now) {
  for (const m of a.herd) {
    const d = a.d + m.dd, k = a.k;
    if (k.legs.length && !m.graze) {
      /* A foot lands when its gait phase crosses ½: footstep sound d/343 later. */
      const w0 = walked(a, prev) / k.stride + m.ph, w1 = walked(a, now) / k.stride + m.ph;
      for (const o of k.legs) if (Math.floor(w1 + o + 0.5) > Math.floor(w0 + o + 0.5)) {
        const px = animalX(a, now) + a.dir * m.dx * a.s;
        if (px > MOUTH_X0 - 200 && px < MOUTH_X1 + 200) footstep(now + d / SOUND_SPEED, d, xNorm(px), k.mass * (a.herd.length > 1 ? 0.6 : 1));
      }
    }
  }
  const px = animalX(a, now), visible = px > MOUTH_X0 - 80 && px < MOUTH_X1 + 80, sg = segmentAt(a, now);
  if (a.kind === "tiranosaurio" && !sg[2] && !a.called && now >= sg[0] + 0.8) {
    a.called = true;
    if (sg[3] !== "sniff") {
      const tAud = now + a.d / SOUND_SPEED; trexCall(tAud, a.d, xNorm(px), sg[3] === "growl");
      pushLog({ kind: sg[3] === "growl" ? "gruñido · tiranosaurio" : "rugido · tiranosaurio", d: a.d, tAud });
      a.jawAt = now; a.jawLen = sg[3] === "growl" ? 1.6 : 2.6;
    }
    if (a.visit) { debris(now + 0.6, 0.8); duckGain.gain.setTargetAtTime(0.8, now + 0.3, 0.4); duckGain.gain.setTargetAtTime(1, now + 7, 1.2); }
  }
  if (visible && a.k.call[1] && now >= a.nextCall) {
    const tAud = now + a.d / SOUND_SPEED, x = xNorm(px);
    if (a.kind === "hadrosaurios") { honk(tAud, a.d, x); pushLog({ kind: "bramido · hadrosaurios", d: a.d, tAud }); }
    if (a.kind === "pterosaurios") { screech(tAud, a.d, x); pushLog({ kind: "chillido · pterosaurio", d: a.d, tAud }); }
    if (a.kind === "sauropodo") { groan(tAud, a.d, x); pushLog({ kind: "gemido · braquiosaurio", d: a.d, tAud }); }
    a.nextCall = now + a.k.call[0] + rand() * (a.k.call[1] - a.k.call[0]);
  }
}

/* ---------- scheduling ---------- */
function tickOutside(now, c) {
  const dt = Math.min(1, now - lastTick); lastTick = now;
  /* Storms and calm stretches alternate every few minutes. */
  if (now >= nextWeather) { stormTarget = stormTarget > 0.5 ? 0 : 1; nextWeather = now + (stormTarget ? 150 + rand() * 210 : 120 + rand() * 180); }
  storm += (stormTarget - storm) * Math.min(1, dt / 40);
  rainGain.gain.setTargetAtTime(0.025 + 0.14 * storm, now, 1);
  insectGain.gain.setTargetAtTime(0.06 * (1 - storm) * (0.4 + c), now, 1);
  if (storm > 0.25 && c > 0.02 && now >= nextBolt) {
    const d = 400 + Math.pow(rand(), 1.6) * 7600, px = MOUTH_X0 + 40 + rand() * (MOUTH_X1 - MOUTH_X0 - 80);
    const tVis = now + 0.05, tAud = tVis + d / SOUND_SPEED;
    visual.push({ kind: "rayo", t: tVis, x: px, d, life: 0.55, seed: rand() * 1000 });
    thunder(tAud, d, xNorm(px)); pushLog({ kind: "trueno", d, tAud });
    nextBolt = now + (5 + rand() * 18) / (storm * (0.35 + c * 1.3));
  }
  if (storm < 0.5 && now >= nextFrog) { frog(now + 0.05); nextFrog = now + (1 + rand() * 5) / (0.4 + c); }
  /* Animals: never an empty scene for more than about a minute. */
  if (c > 0.02 && now >= nextAnimal && animals.length < 4) {
    const r = rand(), kind = r < 0.25 ? "sauropodo" : r < 0.45 ? "tiranosaurio" : r < 0.75 ? "hadrosaurios" : "pterosaurios";
    spawn(now, kind);
    nextAnimal = now + Math.min(animals.length ? 90 : 30, (20 + rand() * 40) / (0.3 + c * 1.4));
  }
  if (!animals.length && nextAnimal > now + 15) nextAnimal = now + 5 + rand() * 10; /* never empty for long */
  if (now >= nextVisit) { spawn(now, "tiranosaurio", { d: 45 + rand() * 15, visit: true }); nextVisit = now + 900 + rand() * 900; }
  for (const a of animals) updateAnimal(a, now - dt, now);
  for (let i = animals.length - 1; i >= 0; i--) if (now > animals[i].end) animals.splice(i, 1);
  for (let i = pops.length - 1; i >= 0; i--) if (now - pops[i].t > 4) pops.splice(i, 1);
}
function tickInside(now) {
  fireRoar.gain.setTargetAtTime(0.32 * fireLevel(now), now, 0.15);
  if (now >= nextPop) { firePop(now + 0.05, rand()); nextPop = now + 0.6 + rand() * 3.5; }
  if (now >= nextDrop) {
    /* A drop leaves a stalactite; its splash is the frame its sound starts. Fall time √(2h/g), h ≈ 4 m. */
    const s = DRIP_SPOTS[Math.floor(rand() * DRIP_SPOTS.length)], fall = 0.9;
    visual.push({ kind: "gota", t: now + 0.05, life: fall, x: s.x, y0: s.len + 6 });
    drip(now + 0.05 + fall);
    nextDrop = now + 3 + rand() * 9;
  }
}

/* ---------- picture ---------- */
/* A tapered limb along a quadratic curve from p0 to p2 (control p1), width w0 → w1, in metres. */
function taper(g, p0, p1, p2, w0, w1) {
  const N = 10, L = [], R = [];
  for (let i = 0; i <= N; i++) {
    const u = i / N, x = (1 - u) * (1 - u) * p0[0] + 2 * u * (1 - u) * p1[0] + u * u * p2[0], y = (1 - u) * (1 - u) * p0[1] + 2 * u * (1 - u) * p1[1] + u * u * p2[1];
    const dx = 2 * (1 - u) * (p1[0] - p0[0]) + 2 * u * (p2[0] - p1[0]), dy = 2 * (1 - u) * (p1[1] - p0[1]) + 2 * u * (p2[1] - p1[1]), n = Math.hypot(dx, dy) || 1;
    const w = (w0 + (w1 - w0) * u) / 2;
    L.push([x - dy / n * w, y + dx / n * w]); R.push([x + dy / n * w, y - dx / n * w]);
  }
  g.beginPath(); g.moveTo(L[0][0], L[0][1]); for (const p of L) g.lineTo(p[0], p[1]); for (const p of R.reverse()) g.lineTo(p[0], p[1]); g.closePath(); g.fill();
}
function leg(g, hx, hy, phase, len, w, digitigrade) {
  const sw = Math.sin(2 * Math.PI * phase), dx = 0.32 * len * sw, lift = Math.max(0, Math.cos(2 * Math.PI * phase)) * 0.18 * len * (sw > 0 ? 1 : 0.2);
  if (digitigrade) {
    const kx = hx + 0.25 * len + dx * 0.5, ky = hy + 0.5 * len - lift, ax = hx - 0.05 * len + dx, ay = hy + 0.85 * len - lift * 0.6;
    g.lineWidth = w; g.beginPath(); g.moveTo(hx, hy); g.lineTo(kx, ky); g.lineTo(ax, ay); g.lineTo(ax + 0.22 * len, hy + len - lift * 0.3); g.stroke();
  } else { g.lineWidth = w; g.beginPath(); g.moveTo(hx, hy); g.lineTo(hx + dx, hy + len - lift); g.stroke(); }
}
function drawSauropod(g, ph, t, seed) {
  const sway = 0.5 * Math.sin(t * 0.5 + seed);
  for (const [hx, o, l] of [[-3.0, 0, 5.2], [3.0, 0.25, 6.0], [-3.6, 0.5, 5.2], [2.5, 0.75, 6.0]]) leg(g, hx, -5.2 - (l - 5.2), ph + o, l, 1.15, false);
  g.beginPath(); g.ellipse(0, -6.6, 5.2, 2.6, -0.06, 0, Math.PI * 2); g.fill();
  taper(g, [3.8, -7.6], [7.2, -11.5], [8.4 + sway * 0.6, -13.8], 1.9, 0.7);
  g.beginPath(); g.ellipse(9.0 + sway * 0.6, -13.9, 0.95, 0.45, 0.15, 0, Math.PI * 2); g.fill();
  taper(g, [-4.6, -6.8], [-9.5, -6.6], [-13.5, -3.6 + sway], 1.8, 0.1);
}
function drawTrex(g, ph, t, seed, mode, jaw) {
  const bob = mode === "walk" ? 0.12 * Math.sin(4 * Math.PI * ph) : 0, sniff = mode === "sniff" ? 0.55 + 0.08 * Math.sin(t * 7) : 0, up = mode === "roar" || mode === "growl" ? -0.35 : 0;
  const hy = bob + sniff + up, tail = 0.25 * Math.sin(t * 1.3 + seed);
  leg(g, -0.1, -3.5, ph + 0.5, 3.5, 0.75, true);
  taper(g, [-2.0, -4.3], [-4.6, -4.4], [-6.8, -3.4 + tail], 1.3, 0.08);
  g.beginPath(); g.ellipse(0.4, -4.15 + bob * 0.5, 2.6, 1.3, -0.06, 0, Math.PI * 2); g.fill();
  taper(g, [2.3, -4.6 + bob * 0.5], [3.1, -5.2 + hy], [3.5, -5.0 + hy], 1.3, 1.0);
  const open = jaw;
  g.beginPath(); g.moveTo(3.1, -5.65 + hy); g.lineTo(4.6, -5.5 + hy); g.lineTo(5.15, -5.08 + hy); g.lineTo(4.95, -4.88 + hy); g.lineTo(3.4, -4.78 + hy); g.closePath(); g.fill();
  g.beginPath(); g.moveTo(3.5, -4.8 + hy); g.lineTo(4.8, -4.8 + hy + open * 0.55); g.lineTo(4.65, -4.55 + hy + open * 0.65); g.lineTo(3.45, -4.42 + hy); g.closePath(); g.fill();
  g.lineWidth = 0.16; g.beginPath(); g.moveTo(2.3, -4.0); g.lineTo(2.75, -3.5 + 0.05 * Math.sin(t * 2)); g.stroke();
  leg(g, 0.1, -3.5, ph, 3.5, 0.75, true);
}
function drawHadrosaur(g, ph, t, seed, graze) {
  const gr = graze ? 2.6 + 0.15 * Math.sin(t * 2 + seed) : 0.1 * Math.sin(4 * Math.PI * ph), tail = 0.2 * Math.sin(t + seed);
  leg(g, -0.3, -2.3, ph + 0.5, 2.3, 0.55, true);
  if (graze) leg(g, 1.6, -2.0, 0.25, 2.0, 0.35, false);
  taper(g, [-1.9, -2.8], [-4, -2.9], [-5.6, -2.2 + tail], 1.0, 0.06);
  g.beginPath(); g.ellipse(0, -2.7, 2.2, 1.0, -0.08, 0, Math.PI * 2); g.fill();
  taper(g, [1.7, -3.0], [2.5, -3.7 + gr * 0.5], [3.0, -3.9 + gr], 0.8, 0.5);
  g.beginPath(); g.ellipse(3.3, -4.0 + gr, 0.6, 0.32, 0.2, 0, Math.PI * 2); g.fill();
  g.lineWidth = 0.22; g.beginPath(); g.moveTo(3.1, -4.15 + gr); g.lineTo(1.9, -4.95 + gr); g.stroke();
  leg(g, -0.1, -2.3, ph, 2.3, 0.55, true);
}
function drawPterosaur(g, t, ph) {
  const f = Math.sin(2 * Math.PI * (t * 1.1 + ph));
  g.lineWidth = 0.35; g.lineJoin = "round";
  g.beginPath(); g.moveTo(-4.2, 0.6 - 1.4 * f); g.lineTo(-1.8, -0.4 - 0.6 * f); g.lineTo(0, 0); g.lineTo(1.8, -0.4 - 0.6 * f); g.lineTo(4.2, 0.6 - 1.4 * f); g.stroke();
  g.beginPath(); g.ellipse(0, 0.1, 0.9, 0.3, 0, 0, Math.PI * 2); g.fill();
  g.lineWidth = 0.2; g.beginPath(); g.moveTo(0.6, -0.05); g.lineTo(2.0, -0.3); g.moveTo(0.6, -0.1); g.lineTo(-0.2, -0.7); g.stroke();
}
function drawAnimal(g, a, t, sky) {
  for (const m of a.herd) {
    const d = a.d + m.dd, s = scaleAt(d), x = animalX(a, t) + a.dir * m.dx * a.s;
    if (x < MOUTH_X0 - 400 || x > MOUTH_X1 + 400) continue;
    const haze = Math.max(0, Math.min(0.55, (d - 90) / 1400));
    const col = `rgb(${Math.round(5 + (sky[0] - 5) * haze)},${Math.round(5 + (sky[1] - 5) * haze)},${Math.round(9 + (sky[2] - 9) * haze)})`;
    g.save(); g.fillStyle = col; g.strokeStyle = col; g.lineCap = "round";
    if (a.kind === "pterosaurios") { g.translate(x, a.alt + (m.dy || 0) + 6 * Math.sin(t * 0.7 + m.ph * 6)); g.scale(a.dir * s, s); drawPterosaur(g, t, m.ph); g.restore(); continue; }
    g.translate(x, groundY(d)); g.scale(a.dir * s, s);
    const ph = walked(a, t) / a.k.stride + m.ph, sg = segmentAt(a, t);
    if (a.kind === "sauropodo") drawSauropod(g, ph, t, a.seed + m.ph);
    else if (a.kind === "hadrosaurios") drawHadrosaur(g, m.graze ? m.ph : ph, t, a.seed + m.ph * 5, m.graze);
    else {
      const mode = sg[2] ? "walk" : sg[3], jaw = a.jawAt && t > a.jawAt && t < a.jawAt + a.jawLen ? Math.sin(Math.PI * (t - a.jawAt) / a.jawLen) : 0;
      drawTrex(g, ph, t, a.seed, mode, jaw);
    }
    g.restore();
  }
}
/* A lightning bolt: midpoint displacement from the cloud to the ground, with one branch. */
function boltPath(x, seed, y0, y1) {
  const r = rng(Math.floor(seed)), pts = [[x + (r() - 0.5) * 60, y0], [x, y1]];
  for (let pass = 0; pass < 5; pass++) {
    const next = [pts[0]];
    for (let i = 1; i < pts.length; i++) { const [ax, ay] = pts[i - 1], [bx, by] = pts[i]; next.push([(ax + bx) / 2 + (r() - 0.5) * Math.abs(by - ay) * 0.5, (ay + by) / 2], [bx, by]); }
    pts.splice(0, pts.length, ...next);
  }
  return pts;
}
function flashOf(v, t) {
  /* A strike flickers: return strokes at 0, 70 and 160 ms. */
  const age = t - v.t; let f = 0;
  for (const o of [0, 0.07, 0.16]) if (age >= o) f = Math.max(f, Math.exp(-(age - o) / 0.05));
  return f * Math.min(1, 2500 / v.d);
}
function drawWorld(g, t) {
  let flash = 0;
  for (const v of visual) if (v.kind === "rayo" && t >= v.t && t < v.t + v.life) flash = Math.max(flash, flashOf(v, t));
  const st = storm;
  /* Sky: night blue-grey, darker and cloudier in storms, white-violet in a flash. */
  const top = [10 + 70 * flash, 12 + 70 * flash, 26 + 90 * flash], bot = [52 - 12 * st + 150 * flash, 56 - 12 * st + 140 * flash, 74 - 10 * st + 160 * flash];
  const sky = g.createLinearGradient(0, 100, 0, GROUND_FAR);
  sky.addColorStop(0, `rgb(${top.map(Math.round)})`); sky.addColorStop(1, `rgb(${bot.map(Math.round)})`);
  g.fillStyle = sky; g.fillRect(-20, -20, W + 40, GROUND_FAR + 20);
  for (const [x, y, k] of STARS) { const a = (1 - st) * (0.35 + 0.4 * Math.sin(t * (0.5 + k) + k * 9)) * (y < GROUND_FAR - 30 ? 1 : 0); if (a > 0.02) { g.fillStyle = `rgba(230,228,215,${a})`; g.fillRect(x, y, 1.6, 1.6); } }
  /* The volcano: a far cone with a slow red glow and a plume. */
  const vx = 905, vy = 372, glow = 0.55 + 0.25 * Math.sin(t * 0.21) + 0.1 * Math.sin(t * 1.7);
  const vg = g.createRadialGradient(vx, vy, 0, vx, vy, 110); vg.addColorStop(0, `rgba(230,80,30,${0.55 * glow})`); vg.addColorStop(1, "rgba(0,0,0,0)");
  g.fillStyle = vg; g.fillRect(vx - 120, vy - 120, 240, 200);
  g.fillStyle = `rgba(40,30,34,${0.5})`; for (let i = 0; i < 5; i++) { g.beginPath(); g.arc(vx - 10 - i * 18 + Math.sin(t * 0.1 + i) * 6, vy - 30 - i * 26, 16 + i * 9, 0, Math.PI * 2); g.fill(); }
  g.fillStyle = `rgb(${14 + 40 * flash},${13 + 38 * flash},${19 + 45 * flash})`; g.beginPath(); g.moveTo(820, GROUND_FAR); g.lineTo(vx - 14, vy); g.lineTo(vx + 14, vy); g.lineTo(995, GROUND_FAR); g.closePath(); g.fill();
  g.fillStyle = `rgba(255,120,50,${0.7 * glow})`; g.fillRect(vx - 12, vy - 2, 24, 3);
  /* Storm clouds. */
  if (st > 0.05) for (let i = 0; i < 9; i++) {
    const cx = MOUTH_X0 + ((i * 97 + t * (4 + i)) % (MOUTH_X1 - MOUTH_X0 + 200)) - 100, cy = 130 + (i * 37) % 120;
    g.fillStyle = `rgba(${18 + 120 * flash},${19 + 115 * flash},${28 + 130 * flash},${0.55 * st})`; g.beginPath(); g.ellipse(cx, cy, 120 + i * 9, 34, 0, 0, Math.PI * 2); g.fill();
  }
  for (const v of visual) if (v.kind === "rayo" && t >= v.t && t < v.t + v.life) {
    const f = flashOf(v, t); if (f < 0.05) continue;
    const pts = boltPath(v.x, v.seed, 110, GROUND_FAR - 4 + Math.min(40, 9000 / v.d));
    g.strokeStyle = `rgba(235,230,255,${Math.min(1, f * 1.4)})`; g.lineWidth = 1 + 2.5 * Math.min(1, 2500 / v.d); g.beginPath(); g.moveTo(pts[0][0], pts[0][1]); for (const p of pts) g.lineTo(p[0], p[1]); g.stroke();
  }
  /* The far ridge, then the ground. */
  g.fillStyle = `rgb(${12 + 45 * flash},${12 + 42 * flash},${18 + 50 * flash})`; g.beginPath(); g.moveTo(RIDGE[0][0], GROUND_FAR); for (const [x, y] of RIDGE) g.lineTo(x, y); g.lineTo(RIDGE[RIDGE.length - 1][0], GROUND_FAR); g.closePath(); g.fill();
  /* The plain: wet ground and mist that catch the sky, lighter than any silhouette. */
  const gg = g.createLinearGradient(0, GROUND_FAR, 0, MOUTH_FLOOR + 20);
  gg.addColorStop(0, `rgb(${Math.round(bot[0] * 0.85)},${Math.round(bot[1] * 0.85)},${Math.round(bot[2] * 0.85)})`);
  gg.addColorStop(1, `rgb(${Math.round(18 + 50 * flash)},${Math.round(20 + 50 * flash)},${Math.round(26 + 55 * flash)})`);
  g.fillStyle = gg; g.fillRect(MOUTH_X0 - 20, GROUND_FAR, MOUTH_X1 - MOUTH_X0 + 40, MOUTH_FLOOR - GROUND_FAR + 40);
  /* Plants and animals, far to near. */
  const things = [...PLANTS.map((p) => ({ d: p.d, p })), ...animals.filter((a) => a.kind !== "pterosaurios").map((a) => ({ d: a.d, a }))].sort((u, v) => v.d - u.d);
  const skyCol = bot;
  for (const th of things) {
    if (th.a) { drawAnimal(g, th.a, t, skyCol); continue; }
    const p = th.p, s = scaleAt(p.d), x = p.x, y = groundY(p.d), sw = 0.05 * Math.sin(t * 0.8 + p.seed) * (1 + 1.5 * st), haze = Math.max(0, Math.min(0.5, (p.d - 90) / 1400));
    g.save(); g.translate(x, y); g.scale(s, s); g.rotate(sw);
    g.fillStyle = g.strokeStyle = `rgb(${Math.round(6 + (skyCol[0] - 6) * haze)},${Math.round(7 + (skyCol[1] - 7) * haze)},${Math.round(9 + (skyCol[2] - 9) * haze)})`;
    g.lineWidth = 0.35; g.lineCap = "round";
    g.beginPath(); g.moveTo(0, 0); g.lineTo(0, -p.h); g.stroke();
    for (let i = 0; i < 7; i++) {
      const ang = -Math.PI / 2 + (i - 3) * 0.42, len = p.kind === "cycad" ? 1.6 : 2.4, droop = p.kind === "fern" ? 0.9 : 0.4;
      g.lineWidth = 0.18; g.beginPath(); g.moveTo(0, -p.h); g.quadraticCurveTo(Math.cos(ang) * len * 0.6, -p.h + Math.sin(ang) * len * 0.6, Math.cos(ang) * len, -p.h + Math.sin(ang) * len + droop); g.stroke();
    }
    g.restore();
  }
  for (const a of animals) if (a.kind === "pterosaurios") drawAnimal(g, a, t, skyCol);
  /* Rain at the mouth, heavier in storms. */
  if (!reduceMotion && st > 0.05) {
    g.strokeStyle = `rgba(170,180,200,${0.25 * st})`; g.lineWidth = 1;
    for (const d of RAIN) { d[1] += d[2]; if (d[1] > MOUTH_FLOOR) { d[1] = 100; d[0] = MOUTH_X0 + Math.random() * (MOUTH_X1 - MOUTH_X0); } g.beginPath(); g.moveTo(d[0], d[1]); g.lineTo(d[0] - 2, d[1] + d[2]); g.stroke(); }
  }

  /* The rock, with the mouth cut out (even-odd), shaded by the fire. */
  const L = fireLevel(t), rock = new Path2D(); rock.rect(-20, -20, W + 40, H + 40); mouthPath(rock);
  g.fillStyle = "#0d0b0a"; g.fill(rock, "evenodd");
  g.save(); g.clip(rock, "evenodd");
  const fl = g.createRadialGradient(FIRE_X, FIRE_Y - 20, 10, FIRE_X, FIRE_Y - 20, 760 * (0.85 + 0.15 * L));
  fl.addColorStop(0, `rgba(232,140,55,${0.62 * L})`); fl.addColorStop(0.35, `rgba(150,72,30,${0.32 * L})`); fl.addColorStop(1, "rgba(0,0,0,0)");
  g.fillStyle = fl; g.fillRect(-20, -20, W + 40, H + 40);
  g.fillStyle = "rgba(0,0,0,0.35)"; for (const b of BOULDERS) { g.beginPath(); g.ellipse(b.x, H - 10, b.r * 1.6, b.r, 0, Math.PI, 0); g.fill(); }
  g.fillStyle = `rgba(${60 + 50 * L},${38 + 25 * L},${24 + 10 * L},0.9)`;
  for (const s of STALACTITES) { g.beginPath(); g.moveTo(s.x - s.w / 2, -5); g.lineTo(s.x + s.w / 2, -5); g.lineTo(s.x + 1, s.len); g.closePath(); g.fill(); }
  g.restore();
  /* Drops falling from three stalactites. */
  for (const v of visual) if (v.kind === "gota" && t >= v.t && t < v.t + v.life) {
    const u = (t - v.t) / v.life, y = v.y0 + (H * 0.9 - v.y0) * u * u;
    g.fillStyle = `rgba(${200 + 40 * L},${170 + 30 * L},${120 + 20 * L},0.85)`; g.beginPath(); g.ellipse(v.x + 1, y, 1.6, 3, 0, 0, Math.PI * 2); g.fill();
  }
  /* The fire: logs, flame tongues, embers. */
  g.fillStyle = "#1b120b"; g.save(); g.translate(FIRE_X, FIRE_Y); g.rotate(0.18); g.fillRect(-60, -6, 120, 14); g.rotate(-0.36); g.fillRect(-60, -6, 120, 14); g.restore();
  for (let i = 0; i < 6; i++) {
    const ph = t * (2.1 + i * 0.37) + i * 1.7, hgt = (48 + 26 * Math.sin(ph) + 14 * Math.sin(ph * 2.3)) * (0.75 + 0.35 * L), bx = FIRE_X - 38 + i * 15, sway = 7 * Math.sin(ph * 0.8);
    const fg = g.createLinearGradient(bx, FIRE_Y, bx, FIRE_Y - hgt);
    fg.addColorStop(0, "rgba(255,200,90,0.95)"); fg.addColorStop(0.5, "rgba(240,120,40,0.8)"); fg.addColorStop(1, "rgba(150,40,10,0)");
    g.fillStyle = fg; g.beginPath(); g.moveTo(bx - 12, FIRE_Y); g.quadraticCurveTo(bx - 10 + sway, FIRE_Y - hgt * 0.6, bx + sway * 1.6, FIRE_Y - hgt); g.quadraticCurveTo(bx + 12 + sway, FIRE_Y - hgt * 0.5, bx + 12, FIRE_Y); g.closePath(); g.fill();
  }
  if (!reduceMotion) for (let i = 0; i < 14; i++) {
    const life = 2.4, age = (t * 0.9 + i * 0.37) % life, x = FIRE_X - 30 + ((i * 53) % 60) + 12 * Math.sin(age * 3 + i), y = FIRE_Y - 30 - age * 70;
    g.fillStyle = `rgba(255,170,70,${0.8 * (1 - age / life)})`; g.fillRect(x, y, 2, 2);
  }
  drawGramophone(g, GRAM_X, GRAM_Y, t);
  /* The gramophone and its corner catch the firelight from the left. */
  const gl = g.createRadialGradient(FIRE_X, FIRE_Y, 50, FIRE_X, FIRE_Y, 900); gl.addColorStop(0, "rgba(0,0,0,0)"); gl.addColorStop(1, `rgba(0,0,0,${0.35 - 0.15 * L})`);
  g.fillStyle = gl; g.fillRect(GRAM_X - 120, GRAM_Y - 260, 380, 360);
}

/* ---------- fire mode: the phone as warm firelight for falling asleep (R-0061 AC5) ---------- */
/* Every pixel is amber: r = L, g ≤ 0.55·L, b = 0 (no blue at all, so 8-bit rounding cannot add any), dim, slow flicker
   that follows fireLevel. Low warm light at night suppresses melatonin less than blue-rich light
   (Brainard et al. 2001; Gooley et al. 2011): a comfort feature, not a treatment. */
const fire = { on: false, bright: 0.35, endAt: 0, fadeLen: 0, lock: null, uiUntil: 0, ended: false };
const fireEl = document.createElement("div"), fireCv = document.createElement("canvas"), fireUi = document.createElement("div");
fireEl.className = "fogata"; fireEl.hidden = true; fireEl.setAttribute("role", "dialog"); fireEl.setAttribute("aria-label", "Modo fogata");
fireUi.className = "fogata-ui";
fireUi.innerHTML = `<div class="irow"><label for="fBright">Brillo</label><input id="fBright" type="range" min="0.05" max="0.6" step="0.01" value="0.35"></div>
  <div class="irow"><label for="fTimer">Apagar en</label><select id="fTimer"><option value="0">Nunca</option><option value="15">15 min</option><option value="30" selected>30 min</option><option value="60">1 hora</option><option value="90">1 h 30</option></select></div>
  <button class="ctl" id="fExit" type="button">Salir de la fogata</button><p class="note" id="fInfo">Toca la pantalla para ver estos controles.</p>`;
fireEl.append(fireCv, fireUi); document.body.append(fireEl);
const fireStyle = document.createElement("style");
fireStyle.textContent = `.fogata { position: fixed; inset: 0; z-index: 1000; background: #000; }
.fogata[hidden] { display: none !important; }
.fogata canvas { width: 100%; height: 100%; display: block; }
.fogata-ui { position: absolute; left: 50%; bottom: max(24px, env(safe-area-inset-bottom)); transform: translateX(-50%); width: min(92vw, 360px); padding: 14px 16px; background: rgba(22, 10, 0, 0.85); border: 1px solid #3c2200; color: #d98a10; display: grid; gap: 10px; transition: opacity 0.6s; accent-color: #b86a00; }
.fogata-ui .irow { display: grid; grid-template-columns: 90px 1fr; align-items: center; gap: 10px; }
/* The controls stay amber too: no blue in any colour. */
.fogata-ui label, .fogata-ui .note { color: #c27a0c; }
.fogata-ui select, .fogata-ui button { color: #d98a10; background: #1a0b00; border-color: #3c2200; }
.fogata-ui.hide { opacity: 0; pointer-events: none; }`;
document.head.append(fireStyle);
const fireBtn = document.createElement("button");
fireBtn.className = "ctl"; fireBtn.type = "button"; fireBtn.textContent = "Modo fogata (para dormir)";
$("pause").insertAdjacentElement("afterend", fireBtn);
const fireG = fireCv.getContext("2d");
async function openFire() {
  if (!running) await enter();
  fire.on = true; fire.ended = false; fireEl.hidden = false; fire.uiUntil = performance.now() + 4000;
  setTimer(+$("fTimer").value);
  try { if (fireEl.requestFullscreen) await fireEl.requestFullscreen(); } catch { /* iOS: the fixed overlay already fills the viewport */ }
  await keepAwake();
  requestAnimationFrame(fireFrame);
}
async function keepAwake() {
  try { if ("wakeLock" in navigator && !fire.lock && document.visibilityState === "visible") { fire.lock = await navigator.wakeLock.request("screen"); fire.lock.addEventListener("release", () => { fire.lock = null; }); } } catch { fire.lock = null; }
}
document.addEventListener("visibilitychange", () => { if (fire.on && !fire.ended) keepAwake(); });
function releaseAwake() { if (fire.lock) { fire.lock.release().catch(() => {}); fire.lock = null; } }
function closeFire() {
  fire.on = false; fireEl.hidden = true; releaseAwake();
  if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
  if (ctx && running) master.gain.setTargetAtTime(MASTER, ctx.currentTime, 0.5);
}
function setTimer(min, nowMs = performance.now()) {
  fire.endAt = min > 0 ? nowMs + min * 60000 : 0;
  fire.fadeLen = Math.min(10 * 60000, (min * 60000) / 2);
  if (ctx && running) master.gain.setTargetAtTime(MASTER, ctx.currentTime, 0.5);
}
/* 1 until the fade starts, then a cosine to 0 at the end. */
function timerFactor(nowMs) {
  if (!fire.endAt) return 1;
  const left = fire.endAt - nowMs;
  if (left <= 0) return 0;
  return left >= fire.fadeLen ? 1 : 0.5 - 0.5 * Math.cos(Math.PI * left / fire.fadeLen);
}
let lastFade = 0;
function fireFrame() { if (!fire.on) return; drawFire(performance.now()); requestAnimationFrame(fireFrame); }
function drawFire(nowMs) {
  const f = timerFactor(nowMs);
  if (ctx && running && nowMs - lastFade > 400) { lastFade = nowMs; master.gain.setTargetAtTime(MASTER * f, ctx.currentTime, 0.4); }
  if (f === 0 && !fire.ended) { fire.ended = true; releaseAwake(); if (running) $("pause").click(); }
  const dpr = Math.min(2, window.devicePixelRatio || 1), w = Math.round(fireEl.clientWidth * dpr), h = Math.round(fireEl.clientHeight * dpr);
  if (fireCv.width !== w || fireCv.height !== h) { fireCv.width = w; fireCv.height = h; }
  const t = ctx ? ctx.currentTime : nowMs / 1000, L = fireLevel(t) * fire.bright * f;
  /* Warm colours only: amber(k, warm) is (r, warm·r, 0). */
  const amber = (k, warm, a = 1) => `rgba(${Math.round(255 * k)},${Math.round(255 * k * warm)},0,${a})`;
  fireG.fillStyle = "#000"; fireG.fillRect(0, 0, w, h);
  /* Sized on the short side, so a phone held upright gets the same fire as a wide screen. */
  const m = Math.min(w, h), cx = w * 0.5 + m * 0.02 * Math.sin(t * 0.13), cy = h * 0.84, R = Math.max(w, h) * 0.95;
  const glow = fireG.createRadialGradient(cx, cy, 0, cx, cy, R);
  glow.addColorStop(0, amber(L, 0.42)); glow.addColorStop(0.45, amber(L * 0.45, 0.36)); glow.addColorStop(1, amber(0, 0.3));
  fireG.fillStyle = glow; fireG.fillRect(0, 0, w, h);
  /* A few soft flame tongues, slow: no strobing. */
  for (let i = 0; i < 5; i++) {
    const ph = t * (0.55 + i * 0.09) + i * 1.9, hgt = m * (0.45 + 0.1 * Math.sin(ph) + 0.05 * Math.sin(ph * 1.7)), bx = cx + (i - 2) * m * 0.11, sway = m * 0.02 * Math.sin(ph * 0.7);
    const tg = fireG.createLinearGradient(bx, cy + m * 0.1, bx, cy - hgt);
    /* Fade to the same colour at alpha 0: canvas gradients interpolate unpremultiplied, so fading
       to transparent black would darken the flame's edges. */
    const core = Math.min(1, L * 1.8);
    tg.addColorStop(0, amber(core, 0.55, 0.9)); tg.addColorStop(1, amber(core, 0.45, 0));
    fireG.fillStyle = tg; fireG.beginPath(); fireG.moveTo(bx - m * 0.08, cy + m * 0.1);
    fireG.quadraticCurveTo(bx - m * 0.065 + sway, cy - hgt * 0.5, bx + sway * 1.5, cy - hgt); fireG.quadraticCurveTo(bx + m * 0.07 + sway, cy - hgt * 0.45, bx + m * 0.08, cy + m * 0.1);
    fireG.closePath(); fireG.fill();
  }
  /* The ember bed under the flames. */
  const bed = fireG.createRadialGradient(cx, cy + m * 0.1, 0, cx, cy + m * 0.1, m * 0.42), ember = Math.min(1, L * 1.5);
  bed.addColorStop(0, amber(ember, 0.42, 0.95)); bed.addColorStop(1, amber(ember, 0.35, 0));
  fireG.fillStyle = bed; fireG.fillRect(cx - m * 0.5, cy - m * 0.35, m, m * 0.9);
  fireUi.classList.toggle("hide", nowMs > fire.uiUntil);
  const left = fire.endAt ? Math.max(0, fire.endAt - nowMs) / 60000 : 0;
  $("fInfo").textContent = fire.ended ? "Buenas noches. Toca para volver a encender." : fire.endAt ? `Se apaga en ${Math.ceil(left)} min. Toca la pantalla para ver estos controles.` : "Toca la pantalla para ver estos controles.";
}
fireBtn.addEventListener("click", openFire);
fireEl.addEventListener("pointerdown", (e) => {
  if (fireUi.contains(e.target) && !fireUi.classList.contains("hide")) return;
  fire.uiUntil = performance.now() + 4000;
  if (fire.ended) { fire.ended = false; setTimer(+$("fTimer").value); if (!running) $("pause").click(); keepAwake(); }
});
$("fBright").addEventListener("input", (e) => { fire.bright = +e.target.value; fire.uiUntil = performance.now() + 4000; });
$("fTimer").addEventListener("change", (e) => { setTimer(+e.target.value); fire.uiUntil = performance.now() + 4000; });
$("fExit").addEventListener("click", closeFire);
document.addEventListener("keydown", (e) => { if (e.key === "Escape" && fire.on) closeFire(); });

/* Test hooks (SPEC-0061 §5), only with ?debug=1. */
if (new URLSearchParams(location.search).get("debug") === "1") {
  window.__scene = { animals, visual, log, fire, spawn: (k, o) => spawn(ctx.currentTime, k, o), setTimerSeconds: (s) => { fire.endAt = performance.now() + s * 1000; fire.fadeLen = s * 500; }, fireCanvas: fireCv, openFire, closeFire, storm: () => storm };
}
