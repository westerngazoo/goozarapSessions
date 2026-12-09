/* Nave, entre nebulosas: the third refuge scene (R-0062 / SPEC-0062).
   Inserted by build.sh inside the engine's closure: it uses the engine's helpers directly.
   Space has no air: nothing outside makes a sound. Only what touches the ship is heard. */
const SCENE = {
  slug: "nave",
  name: "Nave entre nebulosas",
  title: "Nave, entre nebulosas",
  subtitle: "Viajando por el espacio, estudiando con el clon maligno de Mozart y Hendrix. El viajero del tiempo atornilló su gramófono a la consola; afuera pasan asteroides, cometas y nebulosas, en silencio. Todo lo que oyes y ves se calcula en vivo: nada es una grabación.",
  cardLine: "Sinfonía blues n.º 1 · todo el sonido se calcula en vivo",
  aria: "Vista desde la cabina de una nave: consola, lámpara y gramófono adentro; por la ventana, una nebulosa, estrellas y asteroides que pasan",
  enterLabel: "Subir a la nave",
  labels: {
    music: "Gramófono", chaos: "Tráfico espacial", wall: "Grosor del casco", hudMusic: "gramófono", quiet: "afuera · el vacío no suena",
    outsideNote: "En el vacío no hay aire que lleve el sonido: los asteroides, los cometas y los planetas pasan en silencio. Solo oyes lo que toca la nave: el polvo y las piedritas que golpean el casco (que vibra con armónicos inarmónicos, como una placa de metal), los propulsores y el motor.",
  },
  defaults: { preset: "camara", chaos: 0.5, wall: 0.35 },
  /* A small metal cabin: short, bright reverb. The "field" is the hull's own ring. */
  room: { rt: 0.7, seed: 81, early: [[5, -8], [8, -10], [13, -13]], lowpass: 6000, wet: 0.25 },
  field: { rt: 1.2, seed: 91 },
  scopeAt: [32, 1080 - 330 - 32],
  buildWorld,
  onEnter(now) { nextAst = now + 2; nextPing = now + 1; nextField = now + 60 + rand() * 60; nextComet = now + 90 + rand() * 120; nextPlanet = now + 40 + rand() * 60; nextWarp = now + 600 + rand() * 600; nextBeep = now + 6; lastTick = now; },
  tickOutside,
  tickInside,
  drawWorld,
  sleep: { label: "Luz de cabina (para dormir)", paint: paintCabinLamp },
};

/* ---------- geometry ---------- */
const WIN = [[190, 64], [1090, 64], [1196, 232], [1120, 474], [160, 474], [84, 232]];
const CX = 640, CY = 268, FOCAL = 210;
function windowPath(p) { p.moveTo(WIN[0][0], WIN[0][1]); for (let i = 1; i < WIN.length; i++) p.lineTo(WIN[i][0], WIN[i][1]); p.closePath(); }
const LIGHT = [-0.62, -0.5];                    /* the nearest star, up and to the left */
const nr = rng(81);

/* ---------- nebulae: fBm value noise, one offscreen canvas per palette ---------- */
const PALETTES = [
  [[60, 20, 90], [150, 50, 140], [240, 150, 120]],
  [[10, 60, 80], [30, 140, 150], [200, 230, 190]],
  [[80, 30, 10], [190, 90, 40], [255, 200, 120]],
  [[40, 30, 100], [170, 60, 120], [120, 170, 255]],
];
function makeNebula(palette, seed) {
  const w = 320, h = 180, cv = document.createElement("canvas"); cv.width = w; cv.height = h;
  const c2 = cv.getContext("2d"), img = c2.createImageData(w, h), r = rng(seed), G = 64, lat = Float32Array.from({ length: G * G }, () => r());
  const val = (x, y) => {
    const xi = Math.floor(x), yi = Math.floor(y), fx = x - xi, fy = y - yi, sx = fx * fx * (3 - 2 * fx), sy = fy * fy * (3 - 2 * fy);
    const L = (i, j) => lat[((j % G) + G) % G * G + ((i % G) + G) % G];
    return (L(xi, yi) * (1 - sx) + L(xi + 1, yi) * sx) * (1 - sy) + (L(xi, yi + 1) * (1 - sx) + L(xi + 1, yi + 1) * sx) * sy;
  };
  const fbm = (x, y) => { let s = 0, a = 0.5, f = 1; for (let o = 0; o < 5; o++) { s += a * val(x * f, y * f); a *= 0.5; f *= 2.03; } return s; };
  const [c1, c2c, c3] = palette, lerp = (a, b, u) => a + (b - a) * u;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const n = fbm(x / 48, y / 48), dust = fbm(x / 22 + 9, y / 22 + 4);
    const dens = Math.max(0, Math.min(1, (n - 0.36) / 0.4)) * Math.max(0, 1 - Math.max(0, dust - 0.55) * 3);
    const u = Math.min(1, dens * 1.4), col = u < 0.5 ? c1.map((v, i) => lerp(v, c2c[i], u * 2)) : c2c.map((v, i) => lerp(v, c3[i], (u - 0.5) * 2));
    const k = (y * w + x) * 4;
    img.data[k] = col[0]; img.data[k + 1] = col[1]; img.data[k + 2] = col[2]; img.data[k + 3] = Math.round(235 * dens);
  }
  c2.putImageData(img, 0, 0);
  return cv;
}
let nebIdx = 0, nebCur = makeNebula(PALETTES[0], 1001), nebNext = null, nebFadeAt = 0;

/* ---------- stars: 3-D points flying toward the viewer ---------- */
const STARS = Array.from({ length: 420 }, () => ({ x: (nr() - 0.5) * 9, y: (nr() - 0.5) * 5, z: 0.05 + nr() * 0.95, w: 0.5 + nr() }));
function respawn(s) { s.x = (nr() - 0.5) * 9; s.y = (nr() - 0.5) * 5; s.z = 1; }

/* ---------- state ---------- */
let nextAst = 0, nextPing = 0, nextField = 0, nextComet = 0, nextPlanet = 0, nextWarp = 0, nextBeep = 0, lastTick = 0;
let field = false, engineGain, warp = null, pings = 0, lastFrame = 0;
const asteroids = [], comets = [], planets = [], ticksDue = [];
const DEBUG = new URLSearchParams(location.search).get("debug") === "1";

/* ---------- 3-D rocks: motoreel compiled to WebAssembly (R-0064 / SPEC-0064, ADR-005) ----------
   The scene keeps owning where every asteroid is; the module turns posed rocks into ordered, shaded polygons in
   canvas pixels. Until it starts, if it fails, or with ?flat=1, the asteroids are drawn flat as before. */
const FACETS_B64 = "__GOOZ_FACETS_B64__";
const FACET_SLOTS = 64, FACET_STRIDE = 8;      /* per slot: X, Y, z, qw, qx, qy, qz, fade */
const fr = rng(64);                            /* rock seeds and spin axes: the scene's rand() sequence is untouched */
const freeSlots = [], facetMs = [];
let facets = null, facetsState = "flat";
(async () => {
  try {
    if (FACETS_B64.startsWith("__") || new URLSearchParams(location.search).get("flat") === "1" || !window.WebAssembly) return;
    const bytes = Uint8Array.from(atob(FACETS_B64), (c) => c.charCodeAt(0));
    const x = (await WebAssembly.instantiate(bytes, {})).instance.exports, rc = x.gf_init(FACET_SLOTS, CX, CY, FOCAL * 1.3);
    if (rc !== 0) throw new Error(`gf_init ${rc}`);
    for (let i = FACET_SLOTS - 1; i >= 0; i--) freeSlots.push(i);
    facets = x; facetsState = "3d";
  } catch (e) { facetsState = `error: ${e.message}`; }
})();
function takeSlot(a) {
  a.slot = -1;
  if (!facets || !freeSlots.length) return;
  const slot = freeSlots.pop();
  if (facets.gf_spawn(slot, a.seed, a.R) === 0) a.slot = slot; else freeSlots.push(slot);
}
function releaseSlot(a) { if (facets && a.slot >= 0) { facets.gf_clear(a.slot); freeSlots.push(a.slot); a.slot = -1; } }

/* ---------- beds: life support, air, engine ---------- */
function buildWorld() {
  /* Life support: a 50 Hz hum and its octave, low and steady (inside, no wall). */
  for (const [f, lv] of [[50, 0.018], [100, 0.008], [150.7, 0.003]]) { const o = osc("sine", f, ctx.currentTime, 1e9), g0 = gain(lv); o.connect(g0); g0.connect(master); }
  const air = ctx.createBufferSource(); air.buffer = colouredNoise("pink", 13.7, 44); air.loop = true;
  const airLP = filt("lowpass", 900), airG = gain(0.05); air.connect(airLP); airLP.connect(airG); airG.connect(master); airG.connect(roomVerb); air.start();
  /* The engine: felt more than heard, through the structure. */
  const eng = ctx.createBufferSource(); eng.buffer = colouredNoise("brown", 10, 55); eng.loop = true;
  const engLP = filt("lowpass", 110); engineGain = gain(0.12);
  eng.connect(engLP); engLP.connect(engineGain); engineGain.connect(master);
  const sub = osc("sine", 32, ctx.currentTime, 1e9), subG = gain(0.35); sub.connect(subG); subG.connect(engineGain);
}

/* ---------- what reaches the hull ---------- */
/* The hull rings like a stiff plate: partials f_k = f0·k·√(1 + B·k²) (Fletcher & Rossing, ch. 3), each decaying on
   its own, the higher ones faster. Where it is struck changes how strongly each mode rings. */
const HULL_F0 = 310, HULL_B = 0.012;
function hullPing(t, x, strength) {
  pings++;
  const tap = outTap(x, strength, 0.18);
  for (let k = 1; k <= 6; k++) {
    const f = HULL_F0 * k * Math.sqrt(1 + HULL_B * k * k), t60 = 1.6 / (1 + 0.45 * k), a = (0.35 + 0.65 * rand()) / Math.pow(k, 0.7);
    const o = osc("sine", f * (0.995 + rand() * 0.01), t, t + t60 + 0.1), e = gain(0);
    e.gain.setValueAtTime(0, t); e.gain.linearRampToValueAtTime(0.22 * a, t + 0.0015); e.gain.setTargetAtTime(0, t + 0.002, t60 / 6.9);
    o.connect(e); e.connect(tap);
  }
  const n = noiseSrc(t, t + 0.01), hp = filt("highpass", 3500), ce = env(t, 0.001, 0.25, 0.0005, 0.002); n.connect(hp); hp.connect(ce); ce.connect(tap);
}
/* Dust: a soft shower of tiny ticks. */
function dust(t) { const x = rand(), tap = outTap(x, 0.05, 0.05), n = noiseSrc(t, t + 0.01), hp = filt("highpass", 5000), e = env(t, 0.0008, 0.5, 0.0003, 0.002); n.connect(hp); hp.connect(e); e.connect(tap); }
/* A thruster puff: the ship sidesteps a rock. Gas leaving a nozzle, heard through the frame. */
function thruster(t, x) {
  const tap = outTap(x, 0.5, 0.2), n = noiseSrc(t, t + 0.8), bp = filt("bandpass", 650, 0.8), e = env(t, 0.32, 0.6, 0.02, 0.12);
  n.connect(bp); bp.connect(e); e.connect(tap);
  const th = osc("sine", 45, t, t + 0.6), te = env(t, 0.1, 0.5, 0.01, 0.12); th.connect(te); te.connect(tap);
}
/* Inside: the console. */
function chime(t) { for (const [f, d] of [[880, 0], [1320, 0.16]]) { const o = osc("sine", f, t + d, t + d + 0.6), e = env(t + d, 0.05, 0.04, 0.005, 0.12); o.connect(e); e.connect(master); e.connect(roomVerb); } }
function beep(t) { const f = 1000 + rand() * 900; for (let i = 0; i < 2; i++) { const s0 = t + i * 0.12, o = osc("sine", f, s0, s0 + 0.2), e = env(s0, 0.04, 0.012, 0.004, 0.02); o.connect(e); e.connect(master); e.connect(roomVerb); } }
/* Hull ticks: metal settling as it warms and cools (artistic licence): a damped version of the hull's ring. */
function hullTick(t) { hullPing(t, 0.15 + rand() * 0.7, 0.08); }

/* Warp: a Shepard–Risset climb. Ten octave-spaced sines all glide up one octave while a fixed bell over log
   frequency sets their levels, so the pitch rises without ever arriving (Shepard 1964; Risset 1969). */
function warpSound(t, dur) {
  const out = gain(0.11); out.connect(master); out.connect(roomVerb);
  const CENTRE = Math.log2(330), WIDTH = 1.6, N = 64;
  for (let i = 0; i < 10; i++) {
    const f0 = 20 * Math.pow(2, i), o = osc("sine", f0, t, t + dur + 0.1), g0 = gain(0), curve = new Float32Array(N);
    o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f0 * 2, t + dur);
    for (let k = 0; k < N; k++) {
      const u = k / (N - 1), lf = Math.log2(f0) + u, bell = Math.exp(-0.5 * Math.pow((lf - CENTRE) / WIDTH, 2));
      curve[k] = bell * Math.min(1, u * dur / 1.2, (1 - u) * dur / 1.8);
    }
    g0.gain.setValueCurveAtTime(curve, t, dur); o.connect(g0); g0.connect(out);
  }
  engineGain.gain.setTargetAtTime(0.32, t, 2); engineGain.gain.setTargetAtTime(0.12, t + dur, 1.5);
  /* Arrival: a soft low whoomp, and the record dips a little (at most −2 dB). */
  const a = t + dur, wh = osc("sine", 70, a, a + 2), we = env(a, 0.2, 0.25, 0.04, 0.4);
  wh.frequency.setValueAtTime(70, a); wh.frequency.exponentialRampToValueAtTime(30, a + 1.2); wh.connect(we); we.connect(master);
  duckGain.gain.setTargetAtTime(0.8, a - 0.5, 0.3); duckGain.gain.setTargetAtTime(1, a + 1.5, 1);
  for (let i = 0; i < 4; i++) ticksDue.push(a + 2 + rand() * 20);
}
function startWarp(now) {
  if (warp) return;
  const dur = 10;
  warp = { t0: now + 0.1, dur };
  warpSound(now + 0.1, dur);
  nebIdx = (nebIdx + 1) % PALETTES.length; nebNext = makeNebula(PALETTES[nebIdx], 1001 + nebIdx * 17 + Math.floor(rand() * 1000));
  nebFadeAt = now + 0.1 + dur;
  nextWarp = now + 600 + rand() * 600;
}

/* ---------- objects outside: positions are functions of time, so picture and events agree ---------- */
const UNIT_M = 100;                             /* one 3-D unit is 100 m */
function astZ(a, t) { return a.z0 - a.v * (t - a.t0); }
function spawnAsteroid(now, close) {
  const side = rand() < 0.5 ? -1 : 1, X = close ? side * (0.8 + rand() * 1.4) : side * (1.5 + rand() * 6), Y = (rand() - 0.5) * (close ? 2 : 6);
  const n = 8 + Math.floor(rand() * 5), shape = Array.from({ length: n }, () => 0.7 + rand() * 0.35);
  const a = { t0: now, z0: 32, v: 1.4 + rand() * 2.4, X, Y, R: 0.35 + rand() * 1.3, spin: (rand() - 0.5) * 1.2, rot: rand() * 6, shape, passed: false };
  const u = fr() * 2 - 1, th = fr() * Math.PI * 2, q = Math.sqrt(1 - u * u);
  a.seed = Math.floor(fr() * 4294967296); a.axis = [q * Math.cos(th), q * Math.sin(th), u];
  takeSlot(a);
  asteroids.push(a);
}
function tickOutside(now, c) {
  const dt = Math.min(1, now - lastTick); lastTick = now;
  if (now >= nextField) { field = !field; nextField = now + (field ? 120 + rand() * 180 : 180 + rand() * 180); if (!field) for (let i = 0; i < 3; i++) ticksDue.push(now + 3 + rand() * 15); }
  const busy = (field ? 1 : 0.15) * (0.3 + c * 1.4);
  if (c > 0.02 && now >= nextAst) { spawnAsteroid(now, rand() < 0.12); nextAst = now + (1.5 + rand() * 4) / busy; }
  /* Micrometeoroids and dust hit the hull far more often inside a field. */
  if (c > 0.02 && now >= nextPing) { hullPing(now + 0.02, rand(), 0.25 + 0.75 * Math.pow(rand(), 2)); nextPing = now + (0.6 + rand() * 2.5) / busy; }
  if (field && c > 0.02 && rand() < dt * 6 * c) dust(now + rand() * 0.02);
  for (const a of asteroids) {
    const z = astZ(a, now);
    if (!a.passed && z < 3) {
      a.passed = true;
      const d = Math.hypot(a.X, a.Y) * UNIT_M;
      if (Math.abs(a.X) < 2.4 && Math.abs(a.Y) < 1.6) {
        thruster(now + 0.05, a.X < 0 ? 0.8 : 0.2); chime(now + 0.02);
        pushLog({ kind: "asteroide muy cerca · esquivado", d, tAud: now, silent: true });
      } else pushLog({ kind: "asteroide", d, tAud: now, silent: true });
    }
  }
  for (let i = asteroids.length - 1; i >= 0; i--) if (astZ(asteroids[i], now) < 0.4) { releaseSlot(asteroids[i]); asteroids.splice(i, 1); }
  if (now >= nextComet) {
    const fromLeft = rand() < 0.5;
    comets.push({ t0: now, life: 40 + rand() * 30, x0: fromLeft ? 120 : 1160, y0: 90 + rand() * 120, vx: (fromLeft ? 1 : -1) * (14 + rand() * 10), vy: 2 + rand() * 4 });
    pushLog({ kind: "cometa", d: 4e6, tAud: now, silent: true });
    nextComet = now + 240 + rand() * 240;
  }
  if (now >= nextPlanet) {
    const fromLeft = rand() < 0.5;
    planets.push({ t0: now, life: 160, x0: fromLeft ? -60 : 1340, y0: 150 + rand() * 160, vx: (fromLeft ? 1 : -1) * (8 + rand() * 4), r: 60 + rand() * 50, tilt: (rand() - 0.5) * 0.6, hue: Math.floor(rand() * 3) });
    pushLog({ kind: "planeta anillado", d: 9e7, tAud: now, silent: true });
    nextPlanet = now + 360 + rand() * 360;
  }
  for (const arr of [comets, planets]) for (let i = arr.length - 1; i >= 0; i--) if (now > arr[i].t0 + arr[i].life) arr.splice(i, 1);
  if (now >= nextWarp) startWarp(now);
  if (warp && now > warp.t0 + warp.dur + 4) warp = null;
  if (nebNext && now > nebFadeAt + 4) { nebCur = nebNext; nebNext = null; }
}
function tickInside(now) {
  if (now >= nextBeep) { beep(now + 0.05); nextBeep = now + 15 + rand() * 25; }
  for (let i = ticksDue.length - 1; i >= 0; i--) if (now >= ticksDue[i]) { hullTick(now + 0.02); ticksDue.splice(i, 1); }
}

/* ---------- picture ---------- */
function warpFactor(t) {
  if (!warp) return 0;
  const u = (t - warp.t0) / warp.dur;
  return u < 0 ? 0 : u < 0.15 ? u / 0.15 : u < 0.9 ? 1 : u < 1.1 ? (1.1 - u) / 0.2 : 0;
}
function drawAsteroid(g, a, t) {
  const z = astZ(a, t); if (z <= 0.4) return;
  const px = CX + (a.X / z) * FOCAL * 1.3, py = CY + (a.Y / z) * FOCAL * 1.3, rr = (a.R / z) * FOCAL * 1.3, rot = a.rot + a.spin * (t - a.t0);
  if (rr < 0.6) return;
  const path = new Path2D(), n = a.shape.length;
  for (let i = 0; i < n; i++) { const ang = rot + (i / n) * Math.PI * 2, r = rr * a.shape[i], x = px + Math.cos(ang) * r, y = py + Math.sin(ang) * r; i ? path.lineTo(x, y) : path.moveTo(x, y); }
  path.closePath();
  const fade = Math.min(1, (32 - z) / 6);
  g.save(); g.globalAlpha = fade; g.fillStyle = "#0a0908"; g.fill(path); g.clip(path);
  /* Lit from the nearest star: a warm grey on the near side, falling to black. */
  const lg = g.createLinearGradient(px + LIGHT[0] * rr, py + LIGHT[1] * rr, px - LIGHT[0] * rr * 0.4, py - LIGHT[1] * rr * 0.4);
  lg.addColorStop(0, "rgba(190,170,140,0.95)"); lg.addColorStop(0.55, "rgba(70,60,52,0.6)"); lg.addColorStop(1, "rgba(0,0,0,0)");
  g.fillStyle = lg; g.fillRect(px - rr * 1.5, py - rr * 1.5, rr * 3, rr * 3);
  g.fillStyle = "rgba(0,0,0,0.35)"; for (let i = 0; i < 3; i++) { g.beginPath(); g.arc(px + Math.cos(rot * 0.7 + i * 2.1) * rr * 0.4, py + Math.sin(rot * 0.7 + i * 2.1) * rr * 0.4, rr * 0.18, 0, Math.PI * 2); g.fill(); }
  g.restore();
}
/* The slotted asteroids in 3-D: write their poses (rotation = angle rot + spin·t about their axis; fade as the flat
   drawing's, 0 below its 0.6 px cut), render, then fill each polygon and stroke it 1 px in its own colour, which hides
   the hairline two antialiased fills leave (motoreel's «Facetas»). */
function drawFacets(g, t) {
  const t0 = DEBUG ? performance.now() : 0, mem = facets.memory.buffer;
  const P = new Float64Array(mem, facets.gf_poses(), FACET_SLOTS * FACET_STRIDE);
  for (const a of asteroids) {
    if (a.slot < 0) continue;
    const z = astZ(a, t), rr = (a.R / z) * FOCAL * 1.3, ang = a.rot + a.spin * (t - a.t0), s = Math.sin(ang / 2), o = a.slot * FACET_STRIDE;
    P[o] = a.X; P[o + 1] = a.Y; P[o + 2] = z; P[o + 3] = Math.cos(ang / 2); P[o + 4] = s * a.axis[0]; P[o + 5] = s * a.axis[1]; P[o + 6] = s * a.axis[2];
    P[o + 7] = z <= 0.4 || rr < 0.6 ? 0 : Math.min(1, (32 - z) / 6);
  }
  if (facets.gf_render() > 0) {
    const B = new Float32Array(facets.memory.buffer, facets.gf_polygons(), facets.gf_polygons_len());
    g.save(); g.lineWidth = 1; g.lineJoin = "round";
    for (let i = 0; i < B.length; i += 5 + 2 * B[i]) {
      const k = B[i], col = `rgb(${B[i + 1]},${B[i + 2]},${B[i + 3]})`;
      g.globalAlpha = B[i + 4]; g.fillStyle = col; g.strokeStyle = col;
      g.beginPath(); g.moveTo(B[i + 5], B[i + 6]); for (let j = 1; j < k; j++) g.lineTo(B[i + 5 + 2 * j], B[i + 6 + 2 * j]); g.closePath();
      g.fill(); g.stroke();
    }
    g.restore();
  }
  if (DEBUG) { facetMs.push(performance.now() - t0); if (facetMs.length > 600) facetMs.shift(); }
}
function drawPlanet(g, p, t) {
  const age = t - p.t0, x = p.x0 + p.vx * age, y = p.y0, r = p.r, a = Math.min(1, age / 8, (p.life - age) / 8);
  const cols = [[["#c9a77a", "#5b4a33"], "rgba(220,200,160,"], [["#8fb3c4", "#2c4450"], "rgba(190,215,225,"], [["#c48a7a", "#4a2a25"], "rgba(230,190,170,"]][p.hue];
  g.save(); g.globalAlpha = a; g.translate(x, y); g.rotate(p.tilt);
  const ring = (front) => { g.strokeStyle = cols[1] + "0.55)"; g.lineWidth = r * 0.12; g.beginPath(); g.ellipse(0, 0, r * 2, r * 0.45, 0, front ? 0 : Math.PI, front ? Math.PI : Math.PI * 2); g.stroke(); };
  ring(false);
  const pg = g.createRadialGradient(LIGHT[0] * r * 0.6, LIGHT[1] * r * 0.6, r * 0.1, 0, 0, r * 1.05);
  pg.addColorStop(0, cols[0][0]); pg.addColorStop(0.7, cols[0][1]); pg.addColorStop(1, "#050505");
  g.fillStyle = pg; g.beginPath(); g.arc(0, 0, r, 0, Math.PI * 2); g.fill();
  ring(true);
  g.restore();
}
function drawComet(g, c, t) {
  const age = t - c.t0, x = c.x0 + c.vx * age, y = c.y0 + c.vy * age, a = Math.min(1, age / 4, (c.life - age) / 4);
  /* The dust tail points away from the star, whatever way the comet moves. */
  const tx = x - LIGHT[0] * 160, ty = y - LIGHT[1] * 160, tg = g.createLinearGradient(x, y, tx, ty);
  tg.addColorStop(0, `rgba(220,235,240,${0.55 * a})`); tg.addColorStop(1, "rgba(220,235,240,0)");
  g.fillStyle = tg; g.beginPath(); g.moveTo(x - LIGHT[1] * 6, y + LIGHT[0] * 6); g.lineTo(tx - LIGHT[1] * 30, ty + LIGHT[0] * 30); g.lineTo(tx + LIGHT[1] * 30, ty - LIGHT[0] * 30); g.lineTo(x + LIGHT[1] * 6, y - LIGHT[0] * 6); g.closePath(); g.fill();
  g.fillStyle = `rgba(245,250,255,${a})`; g.beginPath(); g.arc(x, y, 2.6, 0, Math.PI * 2); g.fill();
}
function drawWorld(g, t) {
  const dt = lastFrame ? Math.min(0.1, t - lastFrame) : 0; lastFrame = t;
  const wf = warpFactor(t), speed = 0.02 + wf * 0.8;
  const win = new Path2D(); windowPath(win);
  g.save(); g.clip(win);
  const bg = g.createLinearGradient(0, 60, 0, 480); bg.addColorStop(0, "#020309"); bg.addColorStop(1, "#05060d");
  g.fillStyle = bg; g.fillRect(0, 0, W, H);
  /* The nebula drifts and turns very slowly; after a jump the new one fades in over 4 s. */
  const drawNeb = (cv, alpha) => { g.save(); g.globalAlpha = alpha * (1 - 0.7 * wf); g.translate(CX, CY); g.rotate(t * 0.0025); g.drawImage(cv, -800, -450, 1600, 900); g.restore(); };
  const xf = nebNext ? Math.max(0, Math.min(1, (t - nebFadeAt) / 4)) : 0;
  drawNeb(nebCur, 1 - xf); if (nebNext && xf > 0) drawNeb(nebNext, xf);
  for (const p of planets) drawPlanet(g, p, t);
  for (const c of comets) drawComet(g, c, t);
  /* Stars: projected 3-D points; in warp, streaks from where each was a moment ago. */
  for (const s of STARS) {
    const z0 = s.z; if (!reduceMotion) s.z -= speed * dt; if (s.z < 0.02) { respawn(s); continue; }
    const px = CX + (s.x / s.z) * FOCAL, py = CY + (s.y / s.z) * FOCAL, b = Math.min(1, (1 - s.z) * 1.4) * s.w;
    if (wf > 0.05) {
      const qx = CX + (s.x / Math.min(1, z0 + speed * 0.12)) * FOCAL, qy = CY + (s.y / Math.min(1, z0 + speed * 0.12)) * FOCAL;
      g.strokeStyle = `rgba(230,235,255,${Math.min(1, b + 0.3)})`; g.lineWidth = 1 + wf; g.beginPath(); g.moveTo(qx, qy); g.lineTo(px, py); g.stroke();
    } else { g.fillStyle = `rgba(235,238,250,${b})`; const sz = 0.6 + (1 - s.z) * 1.8; g.fillRect(px, py, sz, sz); }
  }
  if (facets) drawFacets(g, t);
  for (const a of asteroids.filter((a) => !(facets && a.slot >= 0)).sort((u, v) => astZ(v, t) - astZ(u, t))) drawAsteroid(g, a, t);
  /* Arrival flash. */
  if (warp) { const fa = t - (warp.t0 + warp.dur); if (fa > -0.2 && fa < 1.5) { g.fillStyle = `rgba(255,245,225,${Math.max(0, 0.75 * (1 - Math.abs(fa + 0.2) / 1.5))})`; g.fillRect(0, 0, W, H); } }
  g.restore();

  /* The cabin around the window. */
  const cabin = new Path2D(); cabin.rect(-20, -20, W + 40, H + 40); windowPath(cabin);
  const cg = g.createLinearGradient(0, 0, 0, H); cg.addColorStop(0, "#12161a"); cg.addColorStop(1, "#0a0c0e");
  g.fillStyle = cg; g.fill(cabin, "evenodd");
  g.strokeStyle = "#2a3036"; g.lineWidth = 14; g.lineJoin = "round"; g.stroke(win);
  g.strokeStyle = "#060708"; g.lineWidth = 4; g.stroke(win);
  g.fillStyle = "#161b20"; for (const x of [40, 1240]) g.fillRect(x - 10, 0, 20, H);
  /* Console. */
  g.fillStyle = "#1a1f24"; g.beginPath(); g.moveTo(0, 520); g.lineTo(W, 520); g.lineTo(W, H); g.lineTo(0, H); g.closePath(); g.fill();
  g.fillStyle = "#232a30"; g.fillRect(0, 512, W, 10);
  /* Radar: a sweep and the asteroids as blips. */
  const rx = 330, ry = 612, rr = 62, sweep = (t * 1.3) % (Math.PI * 2);
  g.fillStyle = "#06100d"; g.beginPath(); g.arc(rx, ry, rr, 0, Math.PI * 2); g.fill();
  g.strokeStyle = "rgba(120,200,170,0.25)"; g.lineWidth = 1; for (const k of [0.33, 0.66, 1]) { g.beginPath(); g.arc(rx, ry, rr * k, 0, Math.PI * 2); g.stroke(); }
  const sg2 = g.createRadialGradient(rx, ry, 0, rx, ry, rr); sg2.addColorStop(0, "rgba(120,220,180,0.35)"); sg2.addColorStop(1, "rgba(120,220,180,0)");
  g.fillStyle = sg2; g.beginPath(); g.moveTo(rx, ry); g.arc(rx, ry, rr, sweep - 0.5, sweep); g.closePath(); g.fill();
  for (const a of asteroids) { const z = astZ(a, t), bx = rx + (a.X / 8) * rr, by = ry - (z / 32) * rr; if (Math.hypot(bx - rx, by - ry) < rr) { g.fillStyle = "rgba(150,240,200,0.8)"; g.fillRect(bx - 1, by - 1, 3, 3); } }
  /* A screen with the hull's ring: the six partials of the last pings, as bars. */
  g.fillStyle = "#0a0e10"; g.fillRect(470, 570, 200, 80);
  for (let k = 1; k <= 6; k++) { const h = 8 + 50 * Math.abs(Math.sin(t * (0.7 + k * 0.13) + k)) / Math.pow(k, 0.6); g.fillStyle = "rgba(232,162,58,0.55)"; g.fillRect(470 + 18 + (k - 1) * 30, 640 - h, 14, h); }
  g.fillStyle = "rgba(232,162,58,0.7)"; g.font = "11px 'IBM Plex Mono', monospace"; g.fillText("casco f₀ 310 Hz · B 0.012", 476, 584);
  /* Status lights. */
  for (let i = 0; i < 14; i++) { const on = Math.sin(t * (0.4 + i * 0.17) + i * 3) > 0.2; g.fillStyle = on ? (i % 5 === 0 ? "rgba(224,70,58,0.85)" : "rgba(232,162,58,0.8)") : "#2a2f33"; g.fillRect(720 + i * 14, 560 + (i % 2) * 14, 7, 5); }
  /* The desk lamp: a warm cone on the console. */
  const lx = 150, ly = 540, breathe = 0.9 + 0.1 * Math.sin(t * 0.6);
  const lgw = g.createRadialGradient(lx, ly + 60, 5, lx, ly + 60, 260); lgw.addColorStop(0, `rgba(232,162,58,${0.32 * breathe})`); lgw.addColorStop(1, "rgba(232,162,58,0)");
  g.fillStyle = lgw; g.fillRect(lx - 270, ly - 220, 540, 420);
  g.fillStyle = "#2a2117"; g.beginPath(); g.moveTo(lx - 28, ly); g.lineTo(lx + 28, ly); g.lineTo(lx + 12, ly - 26); g.lineTo(lx - 12, ly - 26); g.closePath(); g.fill();
  g.fillStyle = `rgba(255,214,140,${0.9 * breathe})`; g.fillRect(lx - 16, ly - 2, 32, 3);
  drawGramophone(g, 1010, 650, t);
  /* Bolts that hold the gramophone to the console. */
  g.fillStyle = "#8a8f93"; for (const bx of [930, 1090]) { g.beginPath(); g.arc(bx, 712, 4, 0, Math.PI * 2); g.fill(); }
  /* A faint reflection of the lamp on the window glass. */
  g.save(); g.clip(win); const rf = g.createRadialGradient(260, 420, 10, 260, 420, 300); rf.addColorStop(0, "rgba(232,162,58,0.06)"); rf.addColorStop(1, "rgba(232,162,58,0)"); g.fillStyle = rf; g.fillRect(0, 0, W, H); g.restore();
}

/* ---------- the jump button ---------- */
const warpBtn = document.createElement("button");
warpBtn.className = "ctl"; warpBtn.type = "button"; warpBtn.textContent = "Saltar al hiperespacio";
$("pause").insertAdjacentElement("afterend", warpBtn);
warpBtn.addEventListener("click", async () => { if (!running) await enter(); startWarp(ctx.currentTime); });

/* Sleep mode (engine): the cabin lamp, breathing slowly, 6 times a minute (0.1 Hz), between 70 and 100 %. */
function paintCabinLamp(g, w, h, t, level, amber) {
  const m = Math.min(w, h), cx = w * 0.5, cy = h * 0.5, breath = 0.85 + 0.15 * Math.sin(2 * Math.PI * 0.1 * t), L = level * breath, R = Math.max(w, h) * 0.85;
  const glow = g.createRadialGradient(cx, cy, 0, cx, cy, R);
  glow.addColorStop(0, amber(L * 0.95, 0.42)); glow.addColorStop(0.35, amber(L * 0.45, 0.36)); glow.addColorStop(1, amber(0, 0.3));
  g.fillStyle = glow; g.fillRect(0, 0, w, h);
  const orb = g.createRadialGradient(cx, cy, 0, cx, cy, m * 0.18), core = Math.min(1, L * 1.9);
  orb.addColorStop(0, amber(core, 0.55, 0.95)); orb.addColorStop(1, amber(core, 0.45, 0));
  g.fillStyle = orb; g.beginPath(); g.arc(cx, cy, m * 0.18, 0, Math.PI * 2); g.fill();
}

/* Test hooks (SPEC-0062 §3; SPEC-0064 §6: facets() is "3d", "flat" or the error, facetMs the last draw times), only with ?debug=1. */
if (DEBUG) {
  window.__scene = {
    facets: () => facetsState, facetMs,
    asteroids, comets, planets, log, warp: () => startWarp(ctx.currentTime), pings: () => pings, field: () => field,
    spawnAsteroid: (close) => spawnAsteroid(ctx.currentTime, close), spawnComet: () => { nextComet = 0; }, spawnPlanet: () => { nextPlanet = 0; }, setField: (on) => { field = on; },
  };
}
