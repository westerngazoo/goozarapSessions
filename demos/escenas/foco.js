/* Foco, un cuarto con lluvia: the fifth refuge scene (R-0066 / SPEC-0066).
   Inserted by build.sh inside the engine's closure: it uses the engine's helpers directly.
   Made for reading, maths and coding. The one rule: nothing happens that you did not ask for.
   No random events, no sudden sounds, no sudden movement; the clock is a disc you can see. */
const SCENE = {
  slug: "foco",
  name: "Foco, cuarto con lluvia",
  title: "Foco, cuarto con lluvia",
  subtitle: "Un cuarto con lluvia para leer, hacer matemáticas y programar. Aquí nada suena de golpe ni se mueve de golpe: la lluvia es constante, la música es suave y tú eliges cuándo empieza y termina cada bloque de tiempo. Todo lo que oyes y ves se calcula en vivo: nada es una grabación.",
  cardLine: "Sinfonía blues n.º 1 · todo el sonido se calcula en vivo",
  aria: "Un cuarto de noche con lluvia en la ventana: un escritorio con un cuaderno de matemáticas, una laptop con código y un disco que muestra cuánto tiempo queda",
  enterLabel: "Entrar al cuarto",
  labels: {
    music: "Música", chaos: "Lluvia", wall: "Ventana", hudMusic: "música",
    get quiet() { return phase === "idle" ? "lluvia constante · sin sorpresas" : `${phase === "work" ? "trabajo" : "descanso"} · quedan ${clockText(remaining(clock()))}`; },
    outsideNote: "Aquí no pasa nada que no esperes. La lluvia suena igual todo el rato, sin truenos ni golpes; la imagen casi no se mueve. Tú empiezas cada bloque, y al terminar suena una campanita que sube despacio, no de golpe (se puede apagar).",
  },
  defaults: { preset: "sueno", chaos: 0.5, wall: 0.1 },
  calm: true,   /* engine: no record crackle, an even touch on the beat */
  melody: (bar, pos, chorus) => melodyAt(bar, pos, chorus),
  music: (until) => musicTick(until),   /* classical mode takes over from the blues */
  volume: () => SAFETY.clampVolume(volLevel) ** 2,   /* overall level after the limiter, squared so the slider feels even; never above the ceiling (R-0071) */
  /* A small quiet room: short, soft reverb. */
  room: { rt: 0.5, seed: 61, early: [[6, -10], [10, -13], [15, -16]], lowpass: 5000, wet: 0.2 },
  field: { rt: 1.0, seed: 62 },
  scopeAt: [32, 1080 - 330 - 32],
  buildWorld,
  onEnter() {},
  tickOutside: (now, c) => { if (rainG) rainG.gain.setTargetAtTime(0.32 * c, now, 1.5); },
  tickInside: (now) => tickTimer(now),
  drawWorld,
  sleep: { label: "Luz de lámpara (para dormir)", paint: paintLamp },
};
/* The music starts lower here than in the other scenes. */
$("vMusic").value = 0.4; $("oMusic").textContent = "40%";

/* ---------- sound: rain on the glass, one steady bed ---------- */
let rainG = null;
function buildWorld() {
  /* Two pink loops of 10 and 13.7 s (the sum repeats only after ~137 s, so the ear cannot latch on: Kaernbach 2004),
     band-limited like rain on glass, through the outside bus so the "Ventana" control muffles it. */
  const hp = filt("highpass", 450), lp = filt("lowpass", 6500); rainG = gain(0);
  for (const [secs, seed] of [[10, 71], [13.7, 73]]) { const n = ctx.createBufferSource(); n.buffer = colouredNoise("pink", secs, seed); n.loop = true; n.connect(hp); n.start(); }
  hp.connect(lp); lp.connect(rainG); rainG.connect(outTap(0.5, 1, 0.12));
}

/* ---------- classical pieces (R-0068): public-domain scores played live by the piano ---------- */
/*__PIECES__*/
const PIECES = Object.values(PIECE_TEXTS).map((text) => { const piece = parsePiece(text); return { piece, notes: unfold(piece) }; });
let musicMode = "sinfonia", run = null;

/* ---------- the study loop (R-0069 / SPEC-0069): gooz_synth::study_loop in WebAssembly ----------
   An 8-bar seamless loop (lofi, minimal techno or chill cumbia) played looped; a new style, energy, kick
   or «Otra» renders a second loop and crossfades from the next bar line. Leaving the mode fades out. */
const STUDY_B64 = "__GOOZ_STUDY_B64__";
const STUDY_RATE = 22050, STUDY_BARS = 8, STUDY_XFADE = 1.4, STUDY_FADE_IN = 1.5, STUDY_FADE_OUT = 1.5;
const studyOpt = { style: 0, energy: 1, kick: 2, seed: (Math.random() * 4294967296) >>> 0 };   /* energy 0..4 → 0, .25 .. 1 */
let studyWasm = null, studyLoading = false, studyBusy = false, studyCur = null, studyTimer = 0;
async function studyLoad() {
  if (studyWasm || studyLoading) return;
  studyLoading = true;
  try {
    const bin = Uint8Array.from(atob(STUDY_B64), (c) => c.charCodeAt(0));
    studyWasm = (await WebAssembly.instantiate(bin, {})).instance.exports;
  } catch (e) { console.error("study loop module failed", e); }
  studyLoading = false;
}
/* Renders the loop for studyOpt into an AudioBuffer, or null (and a console error) on failure. */
function studyRender() {
  const x = studyWasm, o = studyOpt;
  const len = x.gs_loop(o.style, o.energy / 4, o.kick, o.seed, STUDY_BARS, STUDY_RATE);
  if (!len) { console.error("study loop error code", x.gs_error()); return null; }
  const buf = ctx.createBuffer(1, len, STUDY_RATE);
  buf.copyToChannel(new Float32Array(x.memory.buffer, x.gs_output(), len).slice(), 0);   /* copy at once: the next gs_loop reuses it */
  return buf;
}
const STUDY_NAMES = ["lofi", "minimal techno", "cumbia chill"];
/* Starts the first loop, or crossfades to a fresh one on the next bar line. */
async function studySwap() {
  if (studyBusy || !ctx) return;
  studyBusy = true;
  try {
    await studyLoad();
    if (!studyWasm || musicMode !== "estudio") return;
    await new Promise((r) => setTimeout(r, 0));   /* let the page paint before the render */
    const buf = studyRender();
    if (!buf) return;
    const now = ctx.currentTime, cur = studyCur;
    const bar = buf.duration / STUDY_BARS;
    const into = cur ? (((now - cur.t0) % cur.bar) + cur.bar) % cur.bar : 0;   /* how far into the current bar */
    const t = cur ? now + 0.05 + (cur.bar - into) % cur.bar : now + 0.1;
    const src = ctx.createBufferSource(), gn = ctx.createGain();
    src.buffer = buf; src.loop = true; src.connect(gn); gn.connect(musicBus);
    gn.gain.setValueAtTime(0, t); gn.gain.linearRampToValueAtTime(1, t + (cur ? STUDY_XFADE : STUDY_FADE_IN));
    src.start(t);
    if (cur) { cur.gain.gain.setValueAtTime(1, t); cur.gain.gain.linearRampToValueAtTime(0, t + STUDY_XFADE); cur.src.stop(t + STUDY_XFADE + 0.05); }
    studyCur = { src, gain: gn, t0: t, bar };
    visual.push({ kind: "chord", t, text: `Estudio · ${STUDY_NAMES[studyOpt.style]} · energía ${studyOpt.energy}/4` });
  } finally { studyBusy = false; }
}
/* Keeps the loop in step with the mode: called from the music tick. */
function studyTick() {
  if (musicMode === "estudio") { if (!studyCur && !studyBusy) studySwap(); return; }
  if (studyCur) {   /* left the mode: fade out and stop */
    const now = ctx.currentTime, c = studyCur; studyCur = null;
    c.gain.gain.cancelScheduledValues(now); c.gain.gain.setValueAtTime(c.gain.gain.value, now);
    c.gain.gain.linearRampToValueAtTime(0, now + STUDY_FADE_OUT); c.src.stop(now + STUDY_FADE_OUT + 0.05);
  }
}
const GAP_S = 6;   /* silence between one pass of the piece and the next */
/* Schedules the notes that start before `until` (audio-clock seconds). Returns true while in classical mode. */
function musicTick(until) {
  studyTick();
  if (musicMode === "estudio") { run = null; return true; }   /* the loop plays itself; the blues stays quiet */
  if (musicMode !== "clasicas") { run = null; return false; }
  const now = ctx.currentTime;
  if (!run || (run.next >= run.p.notes.length && now > run.endAt + GAP_S)) {
    const p = PIECES[run ? (run.idx + 1) % PIECES.length : 0], six = 60 / p.piece.tempo / 4;
    run = { p, idx: PIECES.indexOf(p), six, t0: now + 0.3, next: 0, bar: 0, endAt: now + 0.3 + Math.max(...p.notes.map((n) => n.s + n.len)) * six };
  }
  while (run.next < run.p.notes.length) {
    const n = run.p.notes[run.next], t = run.t0 + n.s * run.six;
    if (t > until) break;
    run.next++;
    if (t < now - 0.1) continue;   /* the page was asleep: skip what is already past, never burst */
    if (n.bar !== run.bar) { run.bar = n.bar; visual.push({ kind: "chord", t, text: `Compás ${n.bar} · ${run.p.piece.title} · ${run.p.piece.composer.split(" (")[0]}` }); }
    play("alberti", 440 * Math.pow(2, (n.midi - 69) / 12), t, n.len * run.six, { vel: n.hand === "right" ? 0.85 : 0.65 }, "piano");
  }
  return true;
}

/* ---------- melodies: slow, repeating phrases, no leaps, no blue notes ----------
   Each melody is 12 bars; a bar lists [position in eighths, scale index, length in eighths].
   Only the steady degrees 3:2, 7:4 and 2:1 (indices 4, 5, 6) plus one 7:3 at most: no 7:6 or 7:5 tension,
   no bends, whole and half notes at 76 bpm. Predictable on purpose: repeating a phrase asks nothing of you
   (Huron, Sweet Anticipation, 2006: expected music is easy to ignore). */
const R = [];
const MELODIES = [
  { name: "Lenta", bars: [[[0,4,8]], [[0,5,8]], [[0,6,4],[4,5,4]], R, [[0,4,8]], [[0,5,4],[4,4,4]], [[0,4,8]], R, [[0,6,8]], [[0,5,4],[4,4,4]], [[0,4,8]], [[0,5,8]]] },
  { name: "Arco", bars: [[[0,4,4],[4,5,4]], [[0,6,8]], [[0,5,4],[4,4,4]], R, [[0,5,4],[4,6,4]], [[0,7,8]], [[0,6,4],[4,5,4]], R, [[0,6,4],[4,5,4]], [[0,5,4],[4,4,4]], [[0,5,8]], [[0,4,8]]] },
  { name: "Eco", bars: [[[0,4,2],[2,5,6]], R, [[0,4,2],[2,5,6]], R, [[0,5,2],[2,6,6]], R, [[0,4,2],[2,5,6]], R, [[0,6,2],[2,5,6]], R, [[0,4,2],[2,5,6]], [[0,5,8]]] },
  { name: "Suspiro", bars: [[[0,6,8]], R, [[0,5,8]], R, [[0,6,8]], [[0,5,8]], [[0,4,8]], R, [[0,5,8]], R, [[0,4,8]], [[0,5,8]]] },
];
let melodyChoice = "auto";
let volLevel = 0.5;
let activePreset = null;   /* R-0071: a melody preset (cockpit/presets.js) takes over from the list above while one is chosen */
function melodyAt(bar, pos, chorus) {
  if (activePreset) {
    const ph = activePreset.phrases[chorus % activePreset.phrases.length][bar].find((x) => x[0] === pos);
    return ph ? [ph[1], ph[2]] : null;
  }
  const m = melodyChoice === "auto" ? MELODIES[chorus % MELODIES.length] : MELODIES.find((x) => x.name === melodyChoice);
  if (!m) return null;
  const n = m.bars[bar].find((x) => x[0] === pos);
  return n ? [n[1], n[2]] : null;
}

/* ---------- the time disc: work and rest blocks that you start ---------- */
let phase = "idle", phaseStart = 0, phaseTotal = 0, blocks = 0;
const remaining = (t) => Math.max(0, phaseStart + phaseTotal - t);
function clockText(s) { const m = Math.floor(s / 60), r = Math.floor(s % 60); return String(m).padStart(2, "0") + ":" + String(r).padStart(2, "0"); }
const blocksBox = document.createElement("section"); blocksBox.className = "box"; blocksBox.setAttribute("aria-labelledby", "h-foco");
blocksBox.innerHTML = `<h2 id="h-foco">Bloques de tiempo</h2>
  <div class="row"><label for="focoVol">Volumen general</label><input id="focoVol" type="range" min="0" max="${SAFETY.VOLUME_CEILING}" step="0.01" value="${volLevel}"><output id="oFocoVol">${Math.round(volLevel * 100)}%</output></div>
  <div class="irow"><label for="focoWork">Trabajo</label><select id="focoWork"><option value="15">15 min</option><option value="25" selected>25 min</option><option value="45">45 min</option><option value="50">50 min</option></select></div>
  <div class="irow"><label for="focoRest">Descanso</label><select id="focoRest"><option value="5" selected>5 min</option><option value="10">10 min</option><option value="15">15 min</option></select></div>
  <div class="irow"><label for="focoMus">Música</label><select id="focoMus"><option value="sinfonia" selected>Sinfonía blues</option><option value="clasicas">Clásicas (piano)</option><option value="estudio">Estudio (loop)</option></select></div>
  <div id="focoStudy" hidden>
    <div class="irow"><label for="focoStyle">Estilo</label><select id="focoStyle"><option value="0" selected>Lofi</option><option value="1">Minimal techno</option><option value="2">Cumbia chill</option></select></div>
    <div class="row"><label for="focoEnergy">Calma ↔ Energía</label><input id="focoEnergy" type="range" min="0" max="4" step="1" value="${studyOpt.energy}"></div>
    <div class="irow"><label for="focoKick">Kick</label><select id="focoKick"><option value="0">Sin kick</option><option value="1">Suave</option><option value="2" selected>Normal</option></select></div>
    <button class="ctl" id="focoOtra" type="button">Otra</button>
  </div>
  <div class="irow"><label for="focoMel">Melodía</label><select id="focoMel"><option value="auto" selected>Cambia cada vuelta</option>${MELODIES.map((m) => `<option>${m.name}</option>`).join("")}<option value="none">Sin melodía</option></select></div>
  <label class="toggle"><input id="focoChime" type="checkbox" checked> Campanita suave al terminar cada bloque</label>
  <button class="ctl" id="focoGo" type="button">Empezar bloque</button>
  <p class="note">Al terminar el trabajo empieza el descanso, y al terminar el descanso otro bloque de trabajo, hasta que lo detengas. El disco se vacía despacio; no hay alarmas.</p>`;
$("pause").closest("section").insertAdjacentElement("afterend", blocksBox);
$("focoVol").addEventListener("input", (e) => {
  volLevel = SAFETY.clampVolume(+e.target.value); $("oFocoVol").textContent = Math.round(volLevel * 100) + "%";
  if (userVol) userVol.gain.setTargetAtTime(SAFETY.clampVolume(volLevel) ** 2, ctx.currentTime, 0.05);
});
$("focoMus").addEventListener("change", (e) => { musicMode = e.target.value; run = null; $("focoStudy").hidden = musicMode !== "estudio"; });
const studyChanged = (delay = 0) => { clearTimeout(studyTimer); studyTimer = setTimeout(() => { if (musicMode === "estudio") studySwap(); }, delay); };
$("focoStyle").addEventListener("change", (e) => { studyOpt.style = +e.target.value; studyChanged(); });
$("focoEnergy").addEventListener("input", (e) => { studyOpt.energy = +e.target.value; studyChanged(400); });   /* wait for the slider to settle */
$("focoKick").addEventListener("change", (e) => { studyOpt.kick = +e.target.value; studyChanged(); });
$("focoOtra").addEventListener("click", () => { studyOpt.seed = (Math.random() * 4294967296) >>> 0; studyChanged(); });
$("focoMel").addEventListener("change", (e) => { melodyChoice = e.target.value; });
const goBtn = $("focoGo");
function startPhase(kind, t) { phase = kind; phaseStart = t; phaseTotal = 60 * +$(kind === "work" ? "focoWork" : "focoRest").value; }
goBtn.addEventListener("click", async () => {
  if (phase !== "idle") { phase = "idle"; goBtn.textContent = "Empezar bloque"; return; }
  if (!running) await enter();
  blocks = 0; startPhase("work", clock()); goBtn.textContent = "Detener bloques";
});
function tickTimer(now) {
  if (phase === "idle" || now < phaseStart + phaseTotal) return;
  const end = phaseStart + phaseTotal;
  if (phase === "work") { blocks++; chime(now + 0.1, [[523.25, 0], [392, 1.8]]); startPhase("rest", end); }
  else { chime(now + 0.1, [[392, 0], [523.25, 1.8]]); startPhase("work", end); }
}
/* The chime is a slow swell (1.4 s to rise, no click at the start), two or three sines like a small bell, very quiet. */
function chime(t, notes) {
  if (!$("focoChime").checked) return;
  for (const [f, dt] of notes) for (const [m, lv] of [[1, 1], [2.01, 0.25], [3.02, 0.08]]) {
    const s = t + dt, o = osc("sine", f * m, s, s + 9), e = env(s, 1.6, 0.03 * lv, 1.4, 0.9);
    o.connect(e); e.connect(master); e.connect(roomVerb);
  }
}

/* ---------- picture: a static room (drawn once), slow rain on the glass, and the disc ---------- */
const WINB = { x: 90, y: 70, w: 560, h: 350 };
const drops = [], dr = rng(66);
const newDrop = (top) => ({ x: WINB.x + 20 + dr() * (WINB.w - 40), y: top ? WINB.y - 10 : WINB.y + dr() * WINB.h, v: 14 + dr() * 20, len: 6 + dr() * 8, a: 0.16 + dr() * 0.14 });
for (let i = 0; i < 70; i++) drops.push(newDrop(false));
const beads = Array.from({ length: 110 }, () => [WINB.x + 10 + dr() * (WINB.w - 20), WINB.y + 10 + dr() * (WINB.h - 20), 0.6 + dr() * 1.2, 0.08 + dr() * 0.1]);
let still = null, lastT = 0;
function buildStill() {
  const c = document.createElement("canvas"); c.width = W; c.height = H; const s = c.getContext("2d");
  /* Wall and floor of the room. */
  const wg = s.createLinearGradient(0, 0, 0, H); wg.addColorStop(0, "#161d23"); wg.addColorStop(1, "#0e1317"); s.fillStyle = wg; s.fillRect(0, 0, W, H);
  /* The window: night sky and a soft, still city, out of focus. */
  s.save(); s.beginPath(); s.roundRect(WINB.x, WINB.y, WINB.w, WINB.h, 6); s.clip();
  const sk = s.createLinearGradient(0, WINB.y, 0, WINB.y + WINB.h); sk.addColorStop(0, "#0a101c"); sk.addColorStop(1, "#14203a"); s.fillStyle = sk; s.fillRect(WINB.x, WINB.y, WINB.w, WINB.h);
  const cr = rng(67);
  for (let i = 0; i < 46; i++) {
    const x = WINB.x + cr() * WINB.w, y = WINB.y + WINB.h * (0.55 + cr() * 0.4), r = 6 + cr() * 16, warm = cr() < 0.7;
    const bg = s.createRadialGradient(x, y, 0, x, y, r); bg.addColorStop(0, warm ? "rgba(232,170,90,0.30)" : "rgba(150,180,220,0.22)"); bg.addColorStop(1, "rgba(0,0,0,0)");
    s.fillStyle = bg; s.fillRect(x - r, y - r, 2 * r, 2 * r);
  }
  s.restore();
  s.strokeStyle = "#2b2219"; s.lineWidth = 14; s.beginPath(); s.roundRect(WINB.x, WINB.y, WINB.w, WINB.h, 6); s.stroke();
  s.lineWidth = 8; s.beginPath(); s.moveTo(WINB.x + WINB.w / 2, WINB.y); s.lineTo(WINB.x + WINB.w / 2, WINB.y + WINB.h); s.moveTo(WINB.x, WINB.y + WINB.h * 0.55); s.lineTo(WINB.x + WINB.w, WINB.y + WINB.h * 0.55); s.stroke();
  /* The desk. */
  const dg = s.createLinearGradient(0, 470, 0, H); dg.addColorStop(0, "#2d2419"); dg.addColorStop(1, "#1a140d"); s.fillStyle = dg; s.fillRect(0, 470, W, H - 470);
  s.fillStyle = "rgba(255,225,170,0.10)"; s.fillRect(0, 470, W, 2);
  /* The lamp's pool of warm light, still. */
  const lg = s.createRadialGradient(250, 560, 10, 250, 560, 330); lg.addColorStop(0, "rgba(232,162,58,0.24)"); lg.addColorStop(1, "rgba(232,162,58,0)"); s.fillStyle = lg; s.fillRect(0, 300, 700, 420);
  s.fillStyle = "#2a2117"; s.beginPath(); s.moveTo(70, 500); s.lineTo(130, 500); s.lineTo(112, 468); s.lineTo(88, 468); s.closePath(); s.fill();
  s.strokeStyle = "#3a2e1f"; s.lineWidth = 5; s.beginPath(); s.moveTo(100, 468); s.lineTo(150, 420); s.lineTo(215, 392); s.stroke();
  s.fillStyle = "#3a2e1f"; s.beginPath(); s.moveTo(196, 380); s.lineTo(250, 384); s.lineTo(238, 404); s.lineTo(206, 402); s.closePath(); s.fill();
  s.fillStyle = "rgba(255,214,140,0.9)"; s.beginPath(); s.ellipse(222, 403, 16, 4, 0.05, 0, Math.PI * 2); s.fill();
  /* A notebook open on a maths proof. */
  s.save(); s.translate(300, 600); s.rotate(-0.04);
  s.fillStyle = "#c9bea6"; s.fillRect(-150, -70, 150, 140); s.fillStyle = "#d3c9b2"; s.fillRect(0, -70, 150, 140);
  s.fillStyle = "rgba(60,50,40,0.25)"; s.fillRect(-1, -70, 2, 140);
  s.fillStyle = "rgba(55,45,35,0.85)"; s.font = "13px 'IBM Plex Mono', monospace";
  s.fillText("e^{iπ} + 1 = 0", -134, -36); s.fillText("Σ 1/n² = π²/6", -134, -8); s.fillText("∫ 1/x dx = ln x", 14, -36); s.fillText("gcd(a,b)=gcd(b,r)", 14, -8);
  s.fillStyle = "rgba(60,50,40,0.18)"; for (let y = 14; y < 62; y += 16) { s.fillRect(-134, y, 120, 1); s.fillRect(14, y, 120, 1); }
  s.restore();
  s.strokeStyle = "#1a1a1d"; s.lineWidth = 4; s.lineCap = "round"; s.beginPath(); s.moveTo(430, 640); s.lineTo(485, 628); s.stroke();
  /* A laptop with a little code on the screen. */
  s.fillStyle = "#11151a"; s.beginPath(); s.roundRect(540, 500, 340, 190, 10); s.fill();
  s.fillStyle = "#0a0f14"; s.beginPath(); s.roundRect(552, 510, 316, 160, 6); s.fill();
  s.font = "13px 'IBM Plex Mono', monospace";
  [[["fn ", "#c792a8"], ["gcd", "#8fb8de"], ["(a: u64, b: u64) -> u64 {", "#aab4bd"]], [["    if ", "#c792a8"], ["b == 0 { a }", "#aab4bd"]], [["    else { ", "#c792a8"], ["gcd", "#8fb8de"], ["(b, a % b) }", "#aab4bd"]], [["}", "#aab4bd"]], [["// la raíz de todo: Euclides", "#5f7a6b"]]].forEach((line, i) => {
    let x = 566; for (const [txt, col] of line) { s.fillStyle = col; s.fillText(txt, x, 536 + i * 20); x += s.measureText(txt).width; }
  });
  s.fillStyle = "#171c22"; s.beginPath(); s.moveTo(520, 690); s.lineTo(900, 690); s.lineTo(920, 712); s.lineTo(500, 712); s.closePath(); s.fill();
  /* A mug and a small speaker, both still. */
  s.fillStyle = "#3a3026"; s.beginPath(); s.roundRect(960, 640, 46, 52, 6); s.fill(); s.strokeStyle = "#3a3026"; s.lineWidth = 6; s.beginPath(); s.arc(1010, 664, 12, -1.2, 1.2); s.stroke();
  s.fillStyle = "#1b2127"; s.beginPath(); s.roundRect(1090, 596, 64, 96, 18); s.fill();
  s.strokeStyle = "rgba(232,162,58,0.55)"; s.lineWidth = 2; s.beginPath(); s.roundRect(1094, 600, 56, 88, 15); s.stroke();
  s.fillStyle = "rgba(232,162,58,0.5)"; s.beginPath(); s.arc(1122, 640, 3, 0, Math.PI * 2); s.fill();
  return c;
}
if (document.fonts && document.fonts.ready) document.fonts.ready.then(() => { still = null; });

const DX = 930, DY = 235, DR = 100;
function drawDisc(g, t) {
  g.fillStyle = "#10151a"; g.beginPath(); g.arc(DX, DY, DR + 14, 0, Math.PI * 2); g.fill();
  g.strokeStyle = "#2a323b"; g.lineWidth = 3; g.stroke();
  g.fillStyle = "#0a0e12"; g.beginPath(); g.arc(DX, DY, DR, 0, Math.PI * 2); g.fill();
  const total = phaseTotal || 1, left = phase === "idle" ? 0 : remaining(t), f = phase === "idle" ? 1 : left / total;
  const col = phase === "rest" ? "92,170,150" : "232,162,58";
  /* What is left: a wedge that ends at 12 o'clock and shrinks. */
  g.fillStyle = `rgba(${col},${phase === "idle" ? 0.16 : 0.62})`; g.beginPath(); g.moveTo(DX, DY); g.arc(DX, DY, DR - 6, -Math.PI / 2 - 2 * Math.PI * f, -Math.PI / 2); g.closePath(); g.fill();
  g.strokeStyle = "rgba(220,230,240,0.35)"; g.lineWidth = 2; for (let i = 0; i < 12; i++) { const a = i * Math.PI / 6; g.beginPath(); g.moveTo(DX + Math.cos(a) * (DR - 2), DY + Math.sin(a) * (DR - 2)); g.lineTo(DX + Math.cos(a) * (DR - (i % 3 === 0 ? 16 : 9)), DY + Math.sin(a) * (DR - (i % 3 === 0 ? 16 : 9))); g.stroke(); }
  g.fillStyle = "#0a0e12"; g.beginPath(); g.arc(DX, DY, 6, 0, Math.PI * 2); g.fill();
  /* The numbers, large and plain; in the last two minutes the colour warms, steadily (no pulsing). */
  const warm = phase === "work" ? Math.max(0, Math.min(1, (120 - left) / 120)) : 0;
  g.textAlign = "center"; g.fillStyle = `rgb(${232},${Math.round(228 - 66 * warm)},${Math.round(212 - 154 * warm)})`;
  g.font = "500 40px 'IBM Plex Mono', monospace"; g.fillText(phase === "idle" ? clockText(60 * +$("focoWork").value) : clockText(left), DX, DY + DR + 60);
  g.fillStyle = "rgba(190,200,210,0.8)"; g.font = "15px 'IBM Plex Mono', monospace";
  g.fillText(phase === "idle" ? "listo · pulsa «Empezar bloque»" : `${phase === "work" ? "trabajo" : "descanso"} · bloques hechos: ${blocks}`, DX, DY + DR + 90);
  g.textAlign = "start";
}
function drawWorld(g, t) {
  if (!still) still = buildStill();
  const dt = lastT ? Math.min(0.1, Math.max(0, t - lastT)) : 0; lastT = t;
  g.drawImage(still, 0, 0);
  /* Rain on the glass: slow drops sliding down, dim; still under reduced motion. */
  g.save(); g.beginPath(); g.roundRect(WINB.x, WINB.y, WINB.w, WINB.h, 6); g.clip();
  for (const b of beads) { g.fillStyle = `rgba(170,195,220,${b[3]})`; g.beginPath(); g.arc(b[0], b[1], b[2], 0, Math.PI * 2); g.fill(); }
  g.lineCap = "round"; g.lineWidth = 2;
  for (let i = 0; i < drops.length; i++) {
    const d = drops[i]; if (!reduceMotion) d.y += d.v * dt; if (d.y - d.len > WINB.y + WINB.h) drops[i] = newDrop(true);
    g.strokeStyle = `rgba(170,195,220,${d.a})`; g.beginPath(); g.moveTo(d.x, d.y - d.len); g.lineTo(d.x, d.y); g.stroke();
  }
  g.restore();
  drawDisc(g, t);
}

/* Sleep mode (engine): the lamp, a steady warm glow, no breathing. */
function paintLamp(g, w, h, t, level, amber) {
  const cx = w * 0.5, cy = h * 0.55, R = Math.max(w, h) * 0.8, glow = g.createRadialGradient(cx, cy, 0, cx, cy, R);
  glow.addColorStop(0, amber(level * 0.8, 0.42)); glow.addColorStop(0.4, amber(level * 0.35, 0.36)); glow.addColorStop(1, amber(0, 0.3));
  g.fillStyle = glow; g.fillRect(0, 0, w, h);
}

/* Test hooks, only with ?debug=1: the timer's state, a way to skip time, and the master level. */
if (new URLSearchParams(location.search).get("debug") === "1") {
  let an = null, buf = null;
  window.__scene = {
    timer: () => ({ phase, total: phaseTotal, left: remaining(clock()), blocks }),
    skip: (s) => { phaseStart -= s; },
    drops: () => drops.length,
    melody: () => (activePreset ? "preset:" + activePreset.id : melodyChoice),
    fade: () => startFade && startFade.gain.value,   /* R-0071: the last-stage fade, 0 -> 1 over >= 10 s */
    attack: () => noteAttack,
    study: () => ({ mode: musicMode, playing: !!studyCur, loaded: !!studyWasm, ...studyOpt, secs: studyCur && studyCur.src.buffer.duration }),
    piece: () => run && { title: run.p.piece.title, next: run.next, of: run.p.notes.length, bar: run.bar },
    rms: () => { if (!an) { an = ctx.createAnalyser(); an.fftSize = 2048; master.connect(an); buf = new Float32Array(2048); } an.getFloatTimeDomainData(buf); let q = 0; for (const x of buf) q += x * x; return Math.sqrt(q / buf.length); },
  };
}

/* ---------- the cockpit deck (R-0071 / SPEC-0071): the focus scene's controls, declared as data ----------
   Each control names the old element it drives (`legacy`), so audio and drawing are unchanged. Runs after the engine has set its defaults. */
setTimeout(() => {
  const storage = { getItem: (k) => { try { return localStorage.getItem(k); } catch (e) { return null; } }, setItem: (k, v) => localStorage.setItem(k, v) };
  const CAP = { sinfonia: "Blues", clasicas: "Piano clásico", estudio: "Estudio" };
  /* Instruments per role, read from the engine's own library, so a preset can only name an instrument that exists. */
  const instruments = Object.fromEntries(ROLES.map((r) => [r.id, { ids: [...r.options, "ninguno"], labels: Object.fromEntries([...r.options, "ninguno"].map((k) => [k, k === "ninguno" ? "Ninguno" : INSTRUMENTS[k].name])) }]));
  const presets = MELODY_PRESETS.usablePresets(MELODY_PRESETS.PRESETS, Object.fromEntries(ROLES.map((r) => [r.id, instruments[r.id].ids])));
  const { state } = mountCockpit({
    doc: document, storage, afterEl: document.querySelector(".frame"),
    config: {
      scene: "foco",
      notice: SAFETY.NOT_THERAPY,
      hide: [".panel"],
      controls: [
        ...MELODY_PRESETS.presetControls(presets, instruments).map((c) => (c.id.startsWith("inst_") ? { ...c, legacy: "#inst-" + c.id.slice(5) } : c)),   /* first: a restored config sets the preset before the values that override it */
        { id: "vol", kind: "range", min: 0, max: SAFETY.VOLUME_CEILING, def: 0.5, ceiling: SAFETY.VOLUME_CEILING, label: "Volumen general", fmt: "pct", legacy: "#focoVol" },   /* ceiling: a saved config never restores a louder master */
        { id: "music", kind: "range", min: 0, max: 1, def: 0.7, label: "Música", fmt: "pct", legacy: "#vMusic" },
        { id: "rain", kind: "range", min: 0, max: 1, def: 0.5, label: "Lluvia", fmt: "pct", legacy: "#vChaos" },
        { id: "window", kind: "range", min: 0, max: 1, def: 0.1, label: "Ventana", fmt: "pct", legacy: "#vWall" },
        { id: "noiseLevel", kind: "range", min: 0, max: 1, def: 0.35, ceiling: 0.6, label: "Ruido", fmt: "pct", legacy: "#vNoise" },
        { id: "noise", kind: "choice", options: ["off", "white", "pink", "brown"], optionLabels: { off: "Sin ruido", white: "Blanco", pink: "Rosa", brown: "Café" }, def: "off", label: "Ruido de fondo", legacy: 'input[name="noise"]' },
        { id: "binaural", kind: "toggle", def: false, label: "Binaural", legacy: "#bin" },
        { id: "mode", kind: "choice", options: ["sinfonia", "clasicas", "estudio"], optionLabels: CAP, def: "sinfonia", label: "Música", legacy: "#focoMus" },
        { id: "melody", kind: "choice", options: ["auto", ...MELODIES.map((m) => m.name), "none"], optionLabels: { auto: "Cambia", none: "Sin melodía" }, def: "auto", label: "Melodía", legacy: "#focoMel" },
        { id: "style", kind: "choice", options: ["0", "1", "2"], optionLabels: { 0: "Lofi", 1: "Minimal techno", 2: "Cumbia chill" }, def: "0", label: "Estilo", legacy: "#focoStyle" },
        { id: "energy", kind: "range", min: 0, max: 4, step: 1, def: 1, label: "Calma ↔ Energía", legacy: "#focoEnergy" },
        { id: "kick", kind: "choice", options: ["0", "1", "2"], optionLabels: { 0: "Sin kick", 1: "Suave", 2: "Normal" }, def: "2", label: "Kick", legacy: "#focoKick" },
        { id: "work", kind: "choice", options: ["15", "25", "45", "50"], optionLabels: { 15: "15 min", 25: "25 min", 45: "45 min", 50: "50 min" }, def: "25", label: "Trabajo", legacy: "#focoWork" },
        { id: "rest", kind: "choice", options: ["5", "10", "15"], optionLabels: { 5: "5 min", 10: "10 min", 15: "15 min" }, def: "5", label: "Descanso", legacy: "#focoRest" },
        { id: "chime", kind: "toggle", def: true, label: "Campanita", legacy: "#focoChime" },
      ],
      modules: [
        { title: "Mezcla", items: [
          { type: "knob", control: "vol" },
          { type: "faders", controls: ["music", "rain", "window", "noiseLevel"] },
          { type: "buttons", control: "noise", showWhen: { control: "babySafe", equals: false } },   /* noise is not offered in the baby mode */
          { type: "toggles", controls: ["binaural", "babySafe"] },
          { type: "actions", actions: [{ label: "Pausar", target: "#pause", mirror: true }, { label: SCENE.sleep.label, target: "#pause + .ctl" }] },
        ] },
        { title: "Música", items: [
          { type: "buttons", control: "mode" },
          { type: "buttons", control: "preset", title: "Preset de melodía", showWhen: { control: "mode", equals: "sinfonia" } },
          { type: "buttons", control: "melody", title: "Melodía (blues)", showWhen: [{ control: "mode", equals: "sinfonia" }, { control: "preset", equals: "none" }] },
          { type: "buttons", control: "style", title: "Estilo", showWhen: { control: "mode", equals: "estudio" } },
          { type: "steps", control: "energy", ends: ["calma", "energía"], showWhen: { control: "mode", equals: "estudio" } },
          { type: "buttons", control: "kick", title: "Kick", showWhen: { control: "mode", equals: "estudio" } },
          { type: "actions", actions: [{ label: "↻ Otra", target: "#focoOtra" }], showWhen: { control: "mode", equals: "estudio" } },
          { type: "drawer", title: "Avanzado", items: [
            { type: "selects", controls: MELODY_PRESETS.ROLES.filter((r) => instruments[r]).map((r) => "inst_" + r) },
            { type: "faders", controls: ["attackMs", "bpm"] },
          ] },
        ] },
        { title: "Tiempo", items: [
          { type: "buttons", control: "work", title: "Trabajo" },
          { type: "buttons", control: "rest", title: "Descanso" },
          { type: "toggles", controls: ["chime"] },
          { type: "actions", actions: [{ label: "▶ Empezar bloque", target: "#focoGo", primary: true, mirror: true }] },
        ] },
      ],
      bay: [
        { label: "Instrumentos", section: "h-inst" }, { label: "Fourier", section: "h-scope" }, { label: "Grabar", section: "h-rec" },
        { label: "Afuera", section: "h-out" }, { label: "Lo que suena", section: "h-music" },
      ],
    },
  });
  /* Presets and the baby rule live in the pure module; the engine side effects (tempo, attack, which melody) are here. */
  MELODY_PRESETS.wirePresets(state, presets);
  state.subscribe((id, v) => {
    if (id === "preset") activePreset = presets.find((p) => p.id === v) || null;
    else if (id === "bpm") setTempo(v);
    else if (id === "attackMs") setNoteAttackMs(v);
  });
}, 0);
