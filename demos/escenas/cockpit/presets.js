/* One concern: the melody presets as data, their validation, and the rules that tie them to the cockpit state (R-0071 / SPEC-0071 §3b).
   Pure: no DOM, no audio, no storage. Data-driven UI: a preset is a row in a table; choosing one replays its values through `state.set`.
   The eight archetypes come from docs/research-calm-music.md; none is a treatment, they are gentle and predictable (slow, soft, no leaps).
   Melodies use the engine's just-intonation scale (index i: ratio SCALE[i % 6], octave i / 6; 0 = 220 Hz): only consonant degrees 0, 2, 4, 5, 6, 8. */
const { MIN_ATTACK_MS, MAX_ATTACK_MS, clampAttackMs } = require("./safety.js");

const ROLES = ["melodia", "alberti", "colchon", "bajo", "percusion"];
const NOISES = ["off", "white", "pink", "brown"];
const BARS = 12, EIGHTHS = 8, MAX_PHRASES = 8, BPM_MIN = 48, BPM_MAX = 84, NOISE_LEVEL_MAX = 0.6;
const R = [];   /* a bar of rest */
const none = { melodia: "ninguno", alberti: "ninguno", colchon: "ninguno", bajo: "ninguno", percusion: "ninguno" };

/* A bar lists [position in eighths, scale index, length in eighths], like foco's MELODIES. */
const PRESETS = [
  { id: "nana", name: "Nana lenta", baby: true, bpm: 58, attackMs: 150, noise: "off", scale: [4, 5, 6],
    instrumentByRole: { ...none, melodia: "flauta", colchon: "cuerdas" },
    phrases: [[[[0,4,4],[4,5,4]], [[0,6,8]], [[0,5,4],[4,4,4]], R, [[0,4,4],[4,5,4]], [[0,6,8]], [[0,5,4],[4,4,4]], R, [[0,5,4],[4,6,4]], [[0,5,4],[4,4,4]], [[0,4,8]], R]] },
  { id: "nocturno", name: "Piano nocturno", bpm: 62, attackMs: 80, noise: "off", scale: [4, 5, 6, 8],
    instrumentByRole: { ...none, melodia: "piano", alberti: "arpa", colchon: "cuerdas" },
    phrases: [[[[0,6,8]], R, [[0,5,4],[4,4,4]], R, [[0,4,8]], [[0,5,8]], [[0,6,4],[4,8,4]], R, [[0,6,8]], [[0,5,4],[4,4,4]], [[0,4,8]], R]] },
  { id: "estudio", name: "Pulso de estudio", bpm: 72, attackMs: 60, noise: "off", scale: [4, 5, 6],
    instrumentByRole: { ...none, melodia: "epiano", alberti: "piano", bajo: "contrabajo" },
    phrases: [[[[0,4,2],[2,5,6]], R, [[0,4,2],[2,5,6]], R, [[0,5,2],[2,6,6]], R, [[0,4,2],[2,5,6]], R, [[0,6,2],[2,5,6]], R, [[0,4,2],[2,5,6]], [[0,5,8]]]] },
  { id: "pad", name: "Pad estático", bpm: 56, attackMs: 200, noise: "off", scale: [0, 4],
    instrumentByRole: { ...none, melodia: "cuerdas", colchon: "cuerdas", bajo: "contrabajo" },   /* a drone of pure fifths, no pulse; may be too constant for people sensitive to sound */
    phrases: [[[[0,0,8]], [[0,0,8]], [[0,4,8]], [[0,4,8]], [[0,0,8]], [[0,0,8]], [[0,4,8]], [[0,4,8]], [[0,0,8]], [[0,0,8]], [[0,4,8]], [[0,4,8]]]] },
  { id: "campanillas", name: "Campanillas lentas", bpm: 60, attackMs: 100, noise: "off", scale: [4, 5, 6, 8],
    instrumentByRole: { ...none, melodia: "campanas", colchon: "cuerdas" },
    phrases: [[[[0,4,8]], R, R, [[0,6,8]], R, R, [[0,5,8]], R, R, [[0,4,8]], R, R]] },
  { id: "respiracion", name: "Respiración", bpm: 52, attackMs: 250, noise: "off", scale: [0, 4, 6],
    instrumentByRole: { ...none, melodia: "flauta", colchon: "cuerdas" },   /* about four breaths a minute: a long rise, a long fall */
    phrases: [[[[0,0,8]], [[0,4,8]], [[0,6,8]], [[0,4,8]], [[0,0,8]], [[0,4,8]], [[0,6,8]], [[0,4,8]], [[0,0,8]], [[0,4,8]], [[0,6,8]], [[0,4,8]]]] },
  { id: "ruido", name: "Ruido suave", bpm: 60, attackMs: 100, noise: "pink", noiseLevel: 0.2, scale: [0],
    instrumentByRole: { ...none },   /* optional and low; never offered with the baby mode */
    phrases: [[R, R, R, R, R, R, R, R, R, R, R, R]] },
  { id: "silencio", name: "Silencio con eventos raros", bpm: 56, attackMs: 120, noise: "off", scale: [4, 6],
    instrumentByRole: { ...none, melodia: "campanas" },
    phrases: [[R, R, R, [[0,4,8]], R, R, R, R, R, R, R, R], [R, R, R, R, R, R, [[0,6,8]], R, R, R, R, R]] },
];

const isPlain = (x) => x !== null && typeof x === "object" && !Array.isArray(x);
const isInt = (x, lo, hi) => Number.isInteger(x) && x >= lo && x <= hi;

/* Contract: `catalog` = { role: [allowed instrument ids] } for every role. Returns { ok: true } or { ok: false, errors: [strings] }; never throws,
   whatever `p` is. Rejects: a bpm outside 48-84, an attack outside MIN..MAX_ATTACK_MS, an unknown instrument or noise, noise in a baby preset,
   a phrase that is not 12 bars, overlapping notes, notes outside the declared scale or the bar, more than 8 phrases. */
function validatePreset(p, catalog) {
  const errors = [], bad = (why) => errors.push(why);
  if (!isPlain(p)) return { ok: false, errors: ["not an object"] };
  if (typeof p.id !== "string" || !/^[a-z][a-z0-9-]{0,23}$/.test(p.id)) bad("id");
  if (typeof p.name !== "string" || !p.name.trim() || p.name.length > 32) bad("name");
  if (typeof p.bpm !== "number" || !Number.isFinite(p.bpm) || p.bpm < BPM_MIN || p.bpm > BPM_MAX) bad("bpm");
  if (typeof p.attackMs !== "number" || !Number.isFinite(p.attackMs) || p.attackMs < MIN_ATTACK_MS || p.attackMs > MAX_ATTACK_MS) bad("attackMs");
  if (!NOISES.includes(p.noise)) bad("noise");
  else if (p.baby === true && p.noise !== "off") bad("a baby preset must have no noise");
  if (p.noise !== "off" && p.noiseLevel !== undefined && !(typeof p.noiseLevel === "number" && p.noiseLevel >= 0 && p.noiseLevel <= NOISE_LEVEL_MAX)) bad("noiseLevel");
  if (!isPlain(p.instrumentByRole)) bad("instrumentByRole");
  else for (const r of ROLES) if (!Array.isArray(catalog && catalog[r]) || !catalog[r].includes(p.instrumentByRole[r])) bad(`instrument for ${r}`);
  const scaleOk = Array.isArray(p.scale) && p.scale.length >= 1 && p.scale.length <= 12 && p.scale.every((i) => isInt(i, 0, 11));
  if (!scaleOk) bad("scale");
  if (!Array.isArray(p.phrases) || p.phrases.length < 1 || p.phrases.length > MAX_PHRASES) bad("phrases");
  else for (const ph of p.phrases) {
    if (!Array.isArray(ph) || ph.length !== BARS) { bad("a phrase needs 12 bars"); continue; }
    for (const bar of ph) {
      if (!Array.isArray(bar) || bar.length > EIGHTHS) { bad("bar"); continue; }
      let end = 0;
      for (const n of bar) {
        const ok = Array.isArray(n) && n.length === 3 && isInt(n[0], 0, EIGHTHS - 1) && isInt(n[1], 0, 11) && isInt(n[2], 1, EIGHTHS) && n[0] >= end && n[0] + n[2] <= EIGHTHS;
        if (!ok) { bad("note"); break; }
        if (scaleOk && !p.scale.includes(n[1])) { bad("note outside the scale"); break; }
        end = n[0] + n[2];
      }
    }
  }
  return errors.length ? { ok: false, errors } : { ok: true };
}

/* The presets of `list` that validate against `catalog` (a broken row is dropped, never half-applied). */
const usablePresets = (list, catalog) => list.filter((p) => validatePreset(p, catalog).ok);

/* The controls the presets and the Avanzado drawer need, as schema declarations (see schema.js).
   `instruments` = { role: { ids: [...], labels: { id: "text" } } }. `def`s are placeholders: the page reads the engine's own defaults. */
function presetControls(presets, instruments) {
  const labels = Object.fromEntries(presets.map((p) => [p.id, p.name]));
  const controls = [
    { id: "preset", kind: "choice", options: ["none", ...presets.map((p) => p.id)], optionLabels: { none: "Libre", ...labels }, def: "none", label: "Preset de melodía" },
    { id: "babySafe", kind: "toggle", def: false, label: "Modo bebé (sin ruido)" },
    { id: "bpm", kind: "range", min: BPM_MIN, max: BPM_MAX, step: 1, def: 76, label: "Tempo (pulsos por minuto)" },
    { id: "attackMs", kind: "range", min: MIN_ATTACK_MS, max: MAX_ATTACK_MS, step: 10, def: MIN_ATTACK_MS, label: "Ataque de las notas (ms)" },
  ];
  const names = { melodia: "Melodía", alberti: "Alberti", colchon: "Colchón", bajo: "Bajo", percusion: "Percusión" };
  for (const r of ROLES) {
    const o = instruments[r];
    if (o && o.ids.length) controls.push({ id: `inst_${r}`, kind: "choice", options: o.ids, optionLabels: o.labels, def: o.ids[0], label: `Instrumento: ${names[r]}` });
  }
  return controls;
}

/* [controlId, value] pairs that apply a preset. babySafe goes first so the noise rule below sees the right mode. */
function assignmentsFor(p) {
  const out = [["babySafe", p.baby === true], ["mode", "sinfonia"], ["bpm", p.bpm], ["attackMs", clampAttackMs(p.attackMs)]];
  for (const r of ROLES) out.push([`inst_${r}`, p.instrumentByRole[r]]);
  out.push(["noise", p.noise]);
  if (p.noise !== "off" && p.noiseLevel !== undefined) out.push(["noiseLevel", p.noiseLevel]);
  return out;
}

/* Wires presets and the baby rule into a state (from createState). Contract: returns an unsubscribe function.
   - choosing a preset replays its assignments through `state.set` (so engine setters and the Avanzado values follow; later edits override them);
   - while `babySafe` is on, any noise other than "off" is set back to "off", whichever of the two changed last (also on restore). */
function wirePresets(state, presets) {
  const byId = new Map(presets.map((p) => [p.id, p]));
  return state.subscribe((id, v) => {
    if (id === "preset") {
      const p = byId.get(v);
      if (p) for (const [cid, val] of assignmentsFor(p)) state.set(cid, val);
    } else if ((id === "babySafe" && v === true) || id === "noise") {
      if (state.get("babySafe") === true && state.get("noise") !== "off") state.set("noise", "off");
    }
  });
}

if (typeof module !== "undefined") module.exports = { PRESETS, ROLES, validatePreset, usablePresets, presetControls, assignmentsFor, wirePresets };
