/* Agujero de gusano: the fourth refuge scene (R-0063 / SPEC-0063), and R-0051's first scene.
   Inserted by build.sh inside the engine's closure: it uses the engine's helpers directly.
   One curve u(t) — how deep the capsule is in the throat's gravity well — drives the radio's pitch, tempo and echo,
   the lensing, the starlight's colour and the station clock. The gramophone and the on-board clock are proper time:
   they never change. */
const SCENE = {
  slug: "agujero",
  name: "Agujero de gusano",
  title: "Agujero de gusano",
  subtitle: "La cápsula del viajero del tiempo cae hacia un agujero de gusano. El gramófono sigue tocando igual: en tu propio tiempo, un segundo dura un segundo. Lo que cambia es lo que llega de lejos: la radio de la estación que dejaste atrás. Todo lo que oyes y ves se calcula en vivo: nada es una grabación.",
  cardLine: "Sinfonía blues n.º 1 · todo el sonido se calcula en vivo",
  aria: "Cabina de madera y latón con un ojo de buey redondo: afuera, un agujero de gusano que muestra otro cielo y dobla la luz de las estrellas; adentro, dos relojes, una radio y un gramófono",
  enterLabel: "Subir a la cápsula",
  labels: {
    music: "Gramófono", chaos: "Radio y relojes", wall: "Tono de la radio", hudMusic: "gramófono",
    /* Read every frame by the engine, so the HUD shows the curve live. */
    get quiet() { return `reloj de la estación ×${dilation(uAt(clock())).toFixed(3)} · el vacío no suena`; },
    outsideNote: "Cerca de una masa el tiempo corre más lento (Schwarzschild, 1916): visto desde el fondo del pozo, el reloj de la estación lejana corre más rápido. Por eso su radio sube de tono (en el cuello, 3:2, una quinta justa), sus pitidos se aceleran, la señal llega dos veces (una rodea el cuello: eco) y la luz de las estrellas se corre al azul. Tu gramófono y tu reloj de a bordo no cambian nunca. Licencias: un agujero de gusano atravesable (Ellis, 1973) no tiene este pozo, aquí le damos uno para poder oírlo; el viaje está comprimido en minutos; y el crujido de la cápsula por las mareas es inventado.",
  },
  defaults: { preset: "camara", chaos: 0.4, wall: 0.15 },
  /* A small wooden cabin: short, warm reverb. The "field" is the radio's own small box. */
  room: { rt: 0.6, seed: 63, early: [[4, -8], [7, -11], [11, -14]], lowpass: 5000, wet: 0.22 },
  field: { rt: 0.5, seed: 64 },
  scopeAt: [32, 1080 - 330 - 32],
  buildWorld,
  onEnter(now) { planTrip(now, 240, 0.12); schedT = now; schedTau = now; enterT = now; nextCreak = now + 5; },
  tickOutside,
  tickInside,
  drawWorld,
  sleep: { label: "Luz del dial (para dormir)", paint: paintDial },
};

/* ---------- the curve (R-0051) ---------- */
/* Gravitational time dilation for a static observer at radius r (Schwarzschild 1916): a far clock seen from r runs
   D = 1/√(1 − r_s/r) times faster. We write r_s/r = K·u, with K chosen so the throat (u = 1) gives exactly 3:2. */
const D_MAX = 3 / 2, K = 1 - 1 / (D_MAX * D_MAX);
function dilation(u) { return 1 / Math.sqrt(1 - K * u); }
const RS = 3e8;                                 /* r_s = 300 000 km (~10⁵ suns): tides of ~0.05 g at the throat */
function radiusAt(u) { return RS / (K * Math.max(0.02, u)); }
/* u(t): keyframes joined by smoothsteps, so the fall eases in and out. */
let keys = [];
function uAt(t) {
  if (!keys.length || t <= keys[0].t) return keys.length ? keys[0].u : 0;
  for (let i = 1; i < keys.length; i++) if (t < keys[i].t) {
    const a = keys[i - 1], b = keys[i], s = (t - a.t) / (b.t - a.t);
    return a.u + (b.u - a.u) * s * s * (3 - 2 * s);
  }
  return keys[keys.length - 1].u;
}
const TRIP = { fall: 90, throat: 20, climb: 75 };
let trip = null, crossAt = Infinity, nextTrip = Infinity, lastCross = -1e9;
/* A trip: [slow approach to u = 0.25] → fall to the throat → throat → climb out. Crossing is mid-throat. */
function planTrip(now, approach, u0) {
  keys = [{ t: now, u: u0 }];
  let t = now;
  if (approach > 0) { t += approach; keys.push({ t, u: 0.25 }); }
  const fallAt = t, uFrom = keys[keys.length - 1].u;
  t += Math.max(20, TRIP.fall * (1 - uFrom) / 0.75); keys.push({ t, u: 1 });
  crossAt = t + TRIP.throat / 2;
  t += TRIP.throat; keys.push({ t, u: 1 });
  t += TRIP.climb; keys.push({ t, u: 0 });
  trip = { fallAt, end: t, off: [(rand() - 0.5) * 160, (rand() - 0.5) * 90], seen: false, falling: false, rushed: false };
  nextTrip = t + 240 + rand() * 360;
}
/* The fall starts now, from wherever the capsule is. Ignored once the throat is reached. */
function startCrossing(now) {
  if (trip && now >= crossAt - TRIP.throat / 2) return;
  const keep = trip && now < crossAt ? trip.off : null;
  planTrip(now, 0, uAt(now));
  if (keep) { trip.off = keep; trip.seen = true; }
}

/* ---------- skies: stars, a band and a spiral galaxy, as points; colours by blackbody temperature ---------- */
/* Blackbody → sRGB, Tanner Helland's fit to Mitchell Charity's table (2012). A source seen with every frequency
   multiplied by D looks like a blackbody at T·D, so blueshift is just a hotter temperature. */
function kelvinRGB(T) {
  const k = T / 100, cl = (v) => Math.max(0, Math.min(255, Math.round(v)));
  if (k <= 66) return [255, cl(99.4708025861 * Math.log(k) - 161.1195681661), k <= 19 ? 0 : cl(138.5177312231 * Math.log(k - 10) - 305.0447927307)];
  return [cl(329.698727446 * Math.pow(k - 60, -0.1332047592)), cl(288.1221695283 * Math.pow(k - 60, -0.0755148492)), 255];
}
const NB = 12, T_LO = 2800, T_HI = 12000;
const binT = (b) => T_LO * Math.pow(T_HI / T_LO, b / (NB - 1));
const tBin = (T) => Math.max(0, Math.min(NB - 1, Math.round((NB - 1) * Math.log(T / T_LO) / Math.log(T_HI / T_LO))));
const TINTS = [[5, 7, 18], [14, 6, 18], [4, 13, 16], [15, 9, 6], [9, 5, 14]];
function makeSky(seed) {
  const r = rng(seed), X = [], Y = [], Wt = [], S = [], B = [];
  const gauss = () => { let s = 0; for (let i = 0; i < 4; i++) s += r(); return (s - 2) * 1.73; };
  const add = (x, y, w, T, s) => { X.push(x); Y.push(y); Wt.push(w); S.push(s); B.push(tBin(T)); };
  for (let i = 0; i < 650; i++) { const w = 0.25 + 0.75 * r() * r(); add((r() - 0.5) * 1500, (r() - 0.5) * 900, w, T_LO * Math.pow(T_HI / T_LO, Math.pow(r(), 1.6)), w > 0.8 ? 2 : 1.3); }
  const a = r() * Math.PI, ca = Math.cos(a), sa = Math.sin(a);
  for (let i = 0; i < 900; i++) { const s = (r() - 0.5) * 1700, o = gauss() * 50; add(ca * s - sa * o, sa * s + ca * o, 0.1 + 0.25 * r(), 3800 + r() * 2500, 1); }
  const gx = (r() - 0.5) * 700, gy = (r() - 0.5) * 360, gr = 45 + r() * 40, squash = 0.35 + r() * 0.45, gro = r() * 6, gc = Math.cos(gro), gs = Math.sin(gro);
  const put = (px, py, w, T) => { const qy = py * squash; add(gx + gc * px - gs * qy, gy + gs * px + gc * qy, w, T, 1); };
  for (let i = 0; i < 120; i++) put(gauss() * gr * 0.12, gauss() * gr * 0.12, 0.5 + 0.4 * r(), 4000);
  for (let i = 0; i < 380; i++) { const s = r(), arm = i % 2, ang = arm * Math.PI + 3.3 * s + gauss() * 0.3, rr = gr * s; put(Math.cos(ang) * rr, Math.sin(ang) * rr, 0.2 + 0.4 * r() * (1 - s), 7000 + 4000 * s); }
  const bins = Array.from({ length: NB }, () => []);
  B.forEach((b, i) => bins[b].push(i));
  return { X: Float32Array.from(X), Y: Float32Array.from(Y), W: Float32Array.from(Wt), S: Float32Array.from(S), bins, tint: TINTS[Math.floor(r() * TINTS.length)] };
}
let skySeed = 6301, skyA = makeSky(skySeed), skyB = makeSky(skySeed + 1);

/* ---------- state ---------- */
let schedT = 0, schedTau = 0, enterT = 0, pips = 0, nextCreak = 0;
let radioIn, radioOut, staticGain, echoDelay, echoGain, wellGain;

/* ---------- beds: the cabin, the radio, the well ---------- */
function buildWorld() {
  const air = ctx.createBufferSource(); air.buffer = colouredNoise("pink", 12.1, 63); air.loop = true;
  const airLP = filt("lowpass", 600), airG = gain(0.035); air.connect(airLP); airLP.connect(airG); airG.connect(master); airG.connect(roomVerb); air.start();
  /* The radio: a narrow band, a little saturation, and a second path (the echo) whose delay follows the curve. */
  radioIn = gain(1); radioOut = gain(0);
  const hp = filt("highpass", 300), bp = filt("bandpass", 1400, 0.6), sat = shaper(1.6);
  radioIn.connect(hp); hp.connect(bp); bp.connect(sat); sat.connect(radioOut);
  const tap = outTap(0.85, 1, 0.05);
  echoDelay = ctx.createDelay(3); echoDelay.delayTime.value = 0.08; echoGain = gain(0);
  radioOut.connect(tap); radioOut.connect(echoDelay); echoDelay.connect(echoGain); echoGain.connect(tap);
  const st = ctx.createBufferSource(); st.buffer = noiseBuf; st.loop = true;
  const stBP = filt("bandpass", 2600, 0.5); staticGain = gain(0); st.connect(stBP); stBP.connect(staticGain); staticGain.connect(radioOut); st.start();
  /* The well: felt more than heard, rising with the curve. */
  const rum = ctx.createBufferSource(); rum.buffer = colouredNoise("brown", 10, 65); rum.loop = true;
  const rumLP = filt("lowpass", 90); wellGain = gain(0); rum.connect(rumLP); rumLP.connect(wellGain); wellGain.connect(master); rum.start();
  const sub = osc("sine", 38, ctx.currentTime, 1e9), subG = gain(0.5); sub.connect(subG); subG.connect(wellGain);
}

/* ---------- the station's signal: everything scaled by D (pitch up, time compressed) ---------- */
function pip(t, n, D) {
  const long = n % 10 === 0, dur = (long ? 0.12 : 0.035) / D, f = 800 * D;
  const o = osc("sine", f, t, t + dur + 0.02), e = env(t, dur, long ? 0.16 : 0.1, 0.002 / D, 0.006 / D); o.connect(e); e.connect(radioIn);
}
/* The call sign: four notes on the blues ratios, ending on 7:4 like the symphony's cadence. */
function callSign(t, D) {
  [1, 7 / 6, 3 / 2, 7 / 4].forEach((r, i) => {
    const s0 = t + i * 0.24 / D, d = 0.2 / D, f = 440 * r * D;
    for (const [type, k, lv] of [["triangle", 1, 0.12], ["sine", 2, 0.04]]) { const o = osc(type, f * k, s0, s0 + d + 0.03), e = env(s0, d, lv, 0.008 / D, 0.03 / D); o.connect(e); e.connect(radioIn); }
  });
}
function stationSignal(t, n, D) { if (n % 30 === 0) callSign(t, D); else pip(t, n, D); }
/* Station time τ = ∫D dt, integrated in 5 ms steps ahead of the clock; a signal at every whole station second. */
function scheduleStation(now, c) {
  const h = 0.005;
  if (schedT < now - 0.05) { schedTau += dilation(uAt(now)) * (now - schedT); schedT = now; } /* after a throttled tab: skip, never flood */
  while (schedT < now + 0.15) {
    const D1 = dilation(uAt(schedT + h / 2)), next = schedTau + D1 * h;
    if (Math.floor(next) > Math.floor(schedTau)) {
      const n = Math.floor(next), tc = schedT + (n - schedTau) / D1;
      pips++; if (c > 0.02) stationSignal(tc, n, D1);
    }
    schedTau = next; schedT += h;
  }
}
function stationTime(t) { return schedTau - dilation(uAt(t)) * (schedT - t); }

/* Tidal stress: the wooden frame creaks, more often deeper in the well (artistic licence). */
function creak(t, u) {
  const n = noiseSrc(t, t + 0.9), bp = filt("bandpass", 190 + rand() * 80, 9), e = env(t, 0.6, 0.09 * u, 0.08, 0.25), p = ctx.createStereoPanner();
  bp.frequency.setValueAtTime(bp.frequency.value, t); bp.frequency.exponentialRampToValueAtTime(bp.frequency.value * 0.7, t + 0.6);
  p.pan.value = rand() * 1.4 - 0.7; n.connect(bp); bp.connect(e); e.connect(p); p.connect(master); p.connect(roomVerb);
}
/* Into the throat: a rush that rises for 8 s, then a low whoomp; the record dips 0.8× (−1.9 dB) and comes back. */
function rush(t, until) {
  const n = noiseSrc(t, until + 0.5), bp = filt("bandpass", 200, 1.2), g0 = gain(0);
  bp.frequency.setValueAtTime(200, t); bp.frequency.exponentialRampToValueAtTime(3000, until);
  g0.gain.setValueAtTime(0, t); g0.gain.linearRampToValueAtTime(0.05, until); g0.gain.linearRampToValueAtTime(0, until + 0.4);
  n.connect(bp); bp.connect(g0); g0.connect(master); g0.connect(roomVerb);
}
function whoomp(a) {
  const wh = osc("sine", 60, a, a + 2.2), we = env(a, 0.3, 0.25, 0.03, 0.5);
  wh.frequency.setValueAtTime(60, a); wh.frequency.exponentialRampToValueAtTime(28, a + 1.4); wh.connect(we); we.connect(master);
  duckGain.gain.setTargetAtTime(0.8, a - 0.5, 0.3); duckGain.gain.setTargetAtTime(1, a + 1.5, 1);
}

function tickOutside(now, c) {
  const u = uAt(now), D = dilation(u), on = c > 0.02;
  radioOut.gain.setTargetAtTime(on ? 0.9 * c : 0, now, 0.1);
  staticGain.gain.setTargetAtTime(on ? 0.25 * (0.3 + 0.7 * u) : 0, now, 0.2);
  /* The echo: a second image of the signal, around the throat. Its delay and level follow the curve. */
  echoDelay.delayTime.setTargetAtTime(0.08 + 1.1 * (D - 1), now, 0.3); echoGain.gain.setTargetAtTime(0.45 * u, now, 0.3);
  wellGain.gain.setTargetAtTime(0.2 * u * u, now, 0.5);
  scheduleStation(now, c);
  if (trip) {
    const r = radiusAt(u);
    if (!trip.seen) { trip.seen = true; pushLog({ kind: "agujero de gusano a la vista", d: r, tAud: now, silent: true }); }
    if (!trip.falling && now >= trip.fallAt) { trip.falling = true; pushLog({ kind: "cayendo hacia el cuello", d: r, tAud: now, silent: true }); }
    if (!trip.rushed && now >= crossAt - 8) { trip.rushed = true; rush(now, crossAt); }
    if (now >= crossAt && lastCross < crossAt) {
      lastCross = crossAt; whoomp(now + 0.02);
      skyA = skyB; skySeed += 1; skyB = makeSky(skySeed + 1);
      pushLog({ kind: `cruzando el cuello · reloj ×${D.toFixed(3)}`, d: r, tAud: now, silent: true });
    }
    if (now >= trip.end) { pushLog({ kind: "otro cielo · fuera del pozo", d: r, tAud: now, silent: true }); trip = null; }
  }
  if (!trip && now >= nextTrip) planTrip(now, 300 + rand() * 120, 0);
}
function tickInside(now) {
  const u = uAt(now);
  if (now >= nextCreak) { if (u > 0.35 && chaos() > 0.02) creak(now + 0.02, u); nextCreak = now + (2 + rand() * 6) / Math.max(0.2, u * u); }
}

/* ---------- picture ---------- */
const CX = 640, CY = 255, PR = 205;             /* the porthole */
const SQUASH = 420;                             /* the other sky, seen through the throat: r' = r_T·tanh(r / SQUASH) */
function binColours(D) { return Array.from({ length: NB }, (_, b) => { const [r, g2, b2] = kelvinRGB(binT(b) * D); return `rgb(${r},${g2},${b2})`; }); }
/* This side's sky. Around the wormhole, each star has two images (point lens: θ± = (β ± √(β² + 4θ_E²))/2, Einstein 1936;
   magnifications μ± = (μ ± 1)/2 with μ = (x² + 2)/(x√(x² + 4)), x = β/θ_E). Just after a crossing, the sky unfolds
   from the throat's squashed view to its true one. */
function drawOutside(g, sky, rot, cw, thE, rT, cols, bright, unfold) {
  const cr = Math.cos(rot), sr = Math.sin(rot), R2 = (PR + 6) * (PR + 6);
  for (let b = 0; b < NB; b++) {
    g.fillStyle = cols[b];
    for (const i of sky.bins[b]) {
      let px = sky.X[i] * cr - sky.Y[i] * sr, py = sky.X[i] * sr + sky.Y[i] * cr;
      if (unfold < 1) { const r0 = Math.hypot(px, py) || 1, k = (PR + 5) * Math.tanh(r0 / SQUASH) / r0; px *= k + (1 - k) * unfold; py *= k + (1 - k) * unfold; }
      const w = sky.W[i] * bright, s = sky.S[i];
      if (thE < 0.5) { const x = CX + px, y = CY + py; if ((x - CX) ** 2 + (y - CY) ** 2 < R2) { g.globalAlpha = Math.min(1, w); g.fillRect(x, y, s, s); } continue; }
      const bx = CX + px - cw[0], by = CY + py - cw[1], beta = Math.max(0.5, Math.hypot(bx, by)), ux = bx / beta, uy = by / beta;
      const root = Math.sqrt(beta * beta + 4 * thE * thE), x = beta / thE, mu = (x * x + 2) / (x * Math.sqrt(x * x + 4));
      const tp = (beta + root) / 2, ix = cw[0] + ux * tp, iy = cw[1] + uy * tp;
      if ((ix - CX) ** 2 + (iy - CY) ** 2 < R2) { g.globalAlpha = Math.min(1, w * (mu + 1) / 2); g.fillRect(ix, iy, s, s); }
      const tm = (root - beta) / 2;
      if (tm > rT) { const jx = cw[0] - ux * tm, jy = cw[1] - uy * tm; if ((jx - CX) ** 2 + (jy - CY) ** 2 < R2) { g.globalAlpha = Math.min(1, w * (mu - 1) / 2); g.fillRect(jx, jy, s, s); } }
    }
  }
  g.globalAlpha = 1;
}
/* The other side, inside the throat: the whole sky squashed into the disc. */
function drawThroat(g, sky, rot, cw, rT, cols, bright) {
  const [tr, tg, tb] = sky.tint, disc = g.createRadialGradient(cw[0], cw[1], 0, cw[0], cw[1], rT);
  disc.addColorStop(0, `rgb(${tr * 2},${tg * 2},${tb * 2})`); disc.addColorStop(1, `rgb(${tr},${tg},${tb})`);
  g.save(); g.beginPath(); g.arc(cw[0], cw[1], rT, 0, Math.PI * 2); g.fillStyle = disc; g.fill(); g.clip();
  const cr = Math.cos(rot), sr = Math.sin(rot), sz = Math.max(0.6, Math.min(1.4, rT / 120));
  for (let b = 0; b < NB; b++) {
    g.fillStyle = cols[b];
    for (const i of sky.bins[b]) {
      const px = sky.X[i] * cr - sky.Y[i] * sr, py = sky.X[i] * sr + sky.Y[i] * cr, r0 = Math.hypot(px, py) || 1, k = rT * Math.tanh(r0 / SQUASH) / r0;
      g.globalAlpha = Math.min(1, sky.W[i] * bright); g.fillRect(cw[0] + px * k, cw[1] + py * k, sky.S[i] * sz, sky.S[i] * sz);
    }
  }
  g.globalAlpha = 1; g.restore();
  /* The Einstein ring: light piled up just outside the throat. */
  /* A radial gradient paints its first stop inside its inner circle, so it starts at the centre, clear up to the rim. */
  const ring = g.createRadialGradient(cw[0], cw[1], 0, cw[0], cw[1], rT * 1.45), rim = 1 / 1.45;
  ring.addColorStop(0, "rgba(220,230,255,0)"); ring.addColorStop(rim * 0.97, "rgba(220,230,255,0)"); ring.addColorStop(rim, "rgba(220,230,255,0.45)");
  ring.addColorStop(rim + 0.06, "rgba(200,215,255,0.14)"); ring.addColorStop(1, "rgba(200,215,255,0)");
  g.fillStyle = ring; g.beginPath(); g.arc(cw[0], cw[1], rT * 1.45, 0, Math.PI * 2); g.fill();
}
function clockFace(g, x, y, r, secs, label, hand) {
  g.fillStyle = "#3a2a18"; g.beginPath(); g.arc(x, y, r + 7, 0, Math.PI * 2); g.fill();
  g.fillStyle = "#d9c9a3"; g.beginPath(); g.arc(x, y, r, 0, Math.PI * 2); g.fill();
  g.strokeStyle = "#3b3226"; g.lineWidth = 2;
  for (let k = 0; k < 12; k++) { const a = k * Math.PI / 6; g.beginPath(); g.moveTo(x + Math.sin(a) * r * 0.82, y - Math.cos(a) * r * 0.82); g.lineTo(x + Math.sin(a) * r * 0.95, y - Math.cos(a) * r * 0.95); g.stroke(); }
  const handAt = (a, len, w, col) => { g.strokeStyle = col; g.lineWidth = w; g.beginPath(); g.moveTo(x, y); g.lineTo(x + Math.sin(a) * len, y - Math.cos(a) * len); g.stroke(); };
  handAt((secs / 43200) * Math.PI * 2, r * 0.5, 4, "#2a2118"); handAt((secs / 3600) * Math.PI * 2, r * 0.75, 3, "#2a2118"); handAt(((secs % 60) / 60) * Math.PI * 2, r * 0.88, 1.5, hand);
  g.fillStyle = "#2a2118"; g.beginPath(); g.arc(x, y, 3, 0, Math.PI * 2); g.fill();
  g.fillStyle = "rgba(232,190,120,0.85)"; g.font = "13px 'Special Elite', 'Courier New', monospace"; g.textAlign = "center"; g.fillText(label, x, y + r + 26); g.textAlign = "start";
}
function drawWorld(g, t) {
  const u = uAt(t), D = dilation(u), cols = binColours(D), bright = 1.2 * (0.75 + 0.25 * D * D);
  const rot = reduceMotion ? 0 : t * 0.0015, visible = trip && t < crossAt;
  const rT = visible ? 5 + 205 * Math.pow(u, 1.5) : 0, thE = rT * 1.35;
  const off = trip ? trip.off : [0, 0], wob = reduceMotion ? 0 : 1;
  const cw = [CX + (1 - u) * (off[0] + wob * 40 * Math.sin(t / 97)), CY + (1 - u) * (off[1] + wob * 25 * Math.sin(t / 131))];
  const since = t - lastCross, unfold = since < 12 ? Math.min(1, Math.max(0, since / 12)) ** 2 * (3 - 2 * Math.min(1, Math.max(0, since / 12))) : 1;

  /* Wood panelling. */
  const wall = g.createLinearGradient(0, 0, 0, H); wall.addColorStop(0, "#1d140c"); wall.addColorStop(1, "#110b06");
  g.fillStyle = wall; g.fillRect(0, 0, W, H);
  g.strokeStyle = "rgba(0,0,0,0.35)"; g.lineWidth = 2; for (let x = 32; x < W; x += 64) { g.beginPath(); g.moveTo(x, 0); g.lineTo(x, 500); g.stroke(); }

  /* Space, through the porthole. */
  g.save(); g.beginPath(); g.arc(CX, CY, PR, 0, Math.PI * 2); g.clip();
  const [ar, ag, ab] = skyA.tint; g.fillStyle = `rgb(${ar},${ag},${ab})`; g.fillRect(CX - PR, CY - PR, PR * 2, PR * 2);
  drawOutside(g, skyA, rot, cw, visible ? thE : 0, rT, cols, bright, unfold);
  if (visible && rT > 1) drawThroat(g, skyB, rot, cw, rT, cols, bright);
  /* Crossing: a flash hides the swap of skies. */
  const fa = t - crossAt; if (fa > -1 && fa < 2) { g.fillStyle = `rgba(235,240,255,${Math.max(0, 0.85 * (1 - Math.abs(fa) / (fa < 0 ? 1 : 2)))})`; g.fillRect(CX - PR, CY - PR, PR * 2, PR * 2); }
  g.restore();
  /* Brass ring and rivets. */
  const brass = g.createLinearGradient(CX - PR, CY - PR, CX + PR, CY + PR); brass.addColorStop(0, "#c9a050"); brass.addColorStop(0.5, "#6e5226"); brass.addColorStop(1, "#a8823c");
  g.strokeStyle = brass; g.lineWidth = 22; g.beginPath(); g.arc(CX, CY, PR + 10, 0, Math.PI * 2); g.stroke();
  g.fillStyle = "#e0c27a"; for (let k = 0; k < 16; k++) { const a = k * Math.PI / 8; g.beginPath(); g.arc(CX + Math.cos(a) * (PR + 10), CY + Math.sin(a) * (PR + 10), 3, 0, Math.PI * 2); g.fill(); }

  /* Two clocks: proper time and the station's. */
  const onboard = 7 * 3600 + 23 * 60 + (t - (enterT || t)), station = 7 * 3600 + 23 * 60 + (stationTime(t) - (enterT || t));
  clockFace(g, 175, 150, 62, onboard, "A BORDO", "#8a2a1e");
  clockFace(g, 175, 350, 62, station, "ESTACIÓN", "#1e4a8a");
  g.fillStyle = "rgba(232,190,120,0.8)"; g.font = "12px 'IBM Plex Mono', monospace"; g.textAlign = "center";
  g.fillText(`${station - onboard >= 0 ? "+" : ""}${(station - onboard).toFixed(1)} s`, 175, 458); g.textAlign = "start";

  /* The radio: a dial whose needle shows D, the echo delay, a speaker grille. */
  const rx = 950, ry = 120, c = chaos(), lit = c > 0.02 ? 0.55 + 0.45 * c : 0.12;
  g.fillStyle = "#3b2715"; g.fillRect(rx, ry, 270, 210); g.fillStyle = "#24170c"; g.fillRect(rx + 10, ry + 10, 250, 190);
  const dial = g.createLinearGradient(rx + 22, 0, rx + 248, 0); dial.addColorStop(0, `rgba(232,162,58,${0.35 * lit})`); dial.addColorStop(1, `rgba(232,140,40,${0.5 * lit})`);
  g.fillStyle = dial; g.fillRect(rx + 22, ry + 22, 226, 56);
  g.strokeStyle = "rgba(40,24,10,0.9)"; g.lineWidth = 1.5;
  for (let k = 0; k <= 10; k++) { const x = rx + 32 + k * 20.6; g.beginPath(); g.moveTo(x, ry + 26); g.lineTo(x, ry + (k % 5 ? 36 : 44)); g.stroke(); }
  g.fillStyle = "rgba(40,24,10,0.9)"; g.font = "11px 'IBM Plex Mono', monospace"; g.fillText("1:1", rx + 26, ry + 72); g.fillText("3:2", rx + 222, ry + 72);
  const nx = rx + 32 + 206 * (D - 1) / (D_MAX - 1); g.strokeStyle = "#8a2a1e"; g.lineWidth = 2; g.beginPath(); g.moveTo(nx, ry + 24); g.lineTo(nx, ry + 76); g.stroke();
  g.fillStyle = "rgba(232,190,120,0.85)"; g.font = "13px 'IBM Plex Mono', monospace";
  g.fillText(`estación ×${D.toFixed(3)}`, rx + 22, ry + 104); g.fillText(`eco ${(0.08 + 1.1 * (D - 1)).toFixed(2)} s`, rx + 22, ry + 124);
  g.fillStyle = "#170e07"; for (let i = 0; i < 6; i++) for (let j = 0; j < 3; j++) { g.beginPath(); g.arc(rx + 150 + i * 18, ry + 140 + j * 18, 5, 0, Math.PI * 2); g.fill(); }

  /* Desk, lamp, the curve on paper, and the gramophone. */
  g.fillStyle = "#2a1a0d"; g.fillRect(0, 500, W, H - 500); g.fillStyle = "#3a2513"; g.fillRect(0, 494, W, 10);
  const lx = 120, ly = 560, lg = g.createRadialGradient(lx, ly + 40, 5, lx, ly + 40, 240);
  lg.addColorStop(0, "rgba(232,162,58,0.3)"); lg.addColorStop(1, "rgba(232,162,58,0)"); g.fillStyle = lg; g.fillRect(lx - 250, ly - 200, 500, 400);
  g.fillStyle = "#2a2117"; g.beginPath(); g.moveTo(lx - 26, ly); g.lineTo(lx + 26, ly); g.lineTo(lx + 11, ly - 24); g.lineTo(lx - 11, ly - 24); g.closePath(); g.fill();
  g.fillStyle = "rgba(255,214,140,0.9)"; g.fillRect(lx - 15, ly - 2, 30, 3);
  /* The curve: D over the next minutes, with the present as a dot. Pinned under the radio, clear of the Fourier view
     a recording lays over the bottom left. */
  const px0 = 885, py0 = 345, pw = 285, ph = 125, t0 = t - 180, t1 = t + 420;
  g.fillStyle = "#cdbb92"; g.fillRect(px0, py0, pw, ph);
  g.strokeStyle = "rgba(60,45,30,0.35)"; g.lineWidth = 1; for (const k of [0, 0.5, 1]) { const y = py0 + ph - 20 - k * (ph - 44); g.beginPath(); g.moveTo(px0 + 34, y); g.lineTo(px0 + pw - 10, y); g.stroke(); }
  g.fillStyle = "#3b2f22"; g.font = "11px 'IBM Plex Mono', monospace"; g.fillText("1:1", px0 + 6, py0 + ph - 16); g.fillText("3:2", px0 + 6, py0 + 28);
  g.fillText("D = 1/√(1 − r_s/r)", px0 + 40, py0 + 16);
  const yOf = (d) => py0 + ph - 20 - (d - 1) / (D_MAX - 1) * (ph - 44), xOf = (tt) => px0 + 34 + (tt - t0) / (t1 - t0) * (pw - 44);
  g.strokeStyle = "#1e4a8a"; g.lineWidth = 2; g.beginPath();
  for (let k = 0; k <= 120; k++) { const tt = t0 + (t1 - t0) * k / 120, y = yOf(dilation(uAt(tt))); k ? g.lineTo(xOf(tt), y) : g.moveTo(xOf(tt), y); }
  g.stroke();
  g.fillStyle = "#8a2a1e"; g.beginPath(); g.arc(xOf(t), yOf(D), 4, 0, Math.PI * 2); g.fill();
  drawGramophone(g, 1010, 650, t);
}

/* ---------- the crossing button ---------- */
const crossBtn = document.createElement("button");
crossBtn.id = "crossBtn"; crossBtn.className = "ctl"; crossBtn.type = "button"; crossBtn.textContent = "Cruzar el agujero";
$("pause").insertAdjacentElement("afterend", crossBtn);
crossBtn.addEventListener("click", async () => { if (!running) await enter(); startCrossing(ctx.currentTime); });

/* Before entering, the porthole already shows a wormhole far away (on the page clock; re-planned on entering). */
planTrip(performance.now() / 1000, 240, 0.12);

/* Sleep mode (engine): the radio dial's glow, a warm band whose needle follows the curve. */
function paintDial(g, w, h, t, level, amber) {
  const cx = w * 0.5, cy = h * 0.5, R = Math.max(w, h) * 0.8, bw = Math.min(w * 0.7, 520), bh = Math.min(h * 0.12, 70);
  const glow = g.createRadialGradient(cx, cy, 0, cx, cy, R);
  glow.addColorStop(0, amber(level * 0.7, 0.45)); glow.addColorStop(0.4, amber(level * 0.3, 0.38)); glow.addColorStop(1, amber(0, 0.3));
  g.fillStyle = glow; g.fillRect(0, 0, w, h);
  const band = g.createLinearGradient(cx - bw / 2, 0, cx + bw / 2, 0);
  band.addColorStop(0, amber(level * 0.9, 0.55, 0.7)); band.addColorStop(1, amber(level, 0.45, 0.85));
  g.fillStyle = band; g.fillRect(cx - bw / 2, cy - bh / 2, bw, bh);
  g.fillStyle = amber(level * 0.25, 0.3, 0.9);
  for (let k = 0; k <= 10; k++) g.fillRect(cx - bw / 2 + 12 + k * (bw - 24) / 10, cy - bh / 2 + 6, 2, k % 5 ? bh * 0.25 : bh * 0.4);
  const D = dilation(uAt(clock())), nx = cx - bw / 2 + 12 + (bw - 24) * (D - 1) / (D_MAX - 1);
  g.fillRect(nx - 1.5, cy - bh / 2 + 3, 3, bh - 6);
}

/* Test hooks (SPEC-0063 §3), only with ?debug=1. */
if (new URLSearchParams(location.search).get("debug") === "1") {
  window.__scene = {
    log, uAt, dilation, keys: () => keys, crossAt: () => crossAt, pips: () => pips, stationTime, cross: () => startCrossing(ctx.currentTime),
    skies: () => [skyA, skyB], kelvinRGB, trip: () => trip,
  };
}

/* ---------- the cockpit deck (R-0071 / SPEC-0071): this scene's controls, declared as data (shared shape in cockpit/refuge.js) ----------
   Each control names the old element it drives (`legacy`), so audio and drawing are unchanged. Runs after the engine has set its defaults. */
setTimeout(() => mountCockpit({
  doc: document, storage: browserStorage(), afterEl: document.querySelector(".frame"),
  config: refugeConfig({ scene: SCENE.slug, labels: SCENE.labels, sleepLabel: SCENE.sleep.label, extraActions: [{ label: "Cruzar el agujero", target: "#crossBtn" }] }),
}), 0);
