/* One concern: the safety defaults of the calm scenes, as numbers and pure clamps (R-0071 / SPEC-0071 §3b, docs/research-calm-music.md).
   Pure: no DOM, no audio, no storage. The engine and the cockpit both call these, so a saved configuration, a preset or a hand-edited
   store cannot get past them. Not a medical claim: these are design heuristics for gentle, predictable sound (see the research note). */

const MIN_ATTACK_MS = 50;     /* soft attacks: heuristic 50-100 ms */
const MAX_ATTACK_MS = 500; 
const MIN_FADE_IN_S = 10;     /* slow fade-in on start: heuristic >= 10 s */
const VOLUME_CEILING = 0.8;   /* highest master slider position; the engine squares it, so this is -4 dB on the slider's own curve */
const SLEEP_TIMER_MINUTES = [30, 45];   /* the timer lengths the research suggests offering */
const NOT_THERAPY = "Esto no es terapia ni sustituye la atención profesional: es sonido ambiente. Mantén el volumen bajo y la bocina lejos; no dejes a un bebé solo con audio continuo toda la noche.";

/* Contract: any value in, a finite number in [MIN_ATTACK_MS, MAX_ATTACK_MS] out (NaN, non-numbers and too-small values give the minimum). */
function clampAttackMs(ms) {
  if (typeof ms !== "number" || !Number.isFinite(ms)) return MIN_ATTACK_MS;
  return Math.min(MAX_ATTACK_MS, Math.max(MIN_ATTACK_MS, ms));
}

/* Contract: a master level in [0, ceiling]; non-numbers give 0 (silence is the safe failure). `ceiling` defaults to VOLUME_CEILING and is itself capped by it. */
function clampVolume(v, ceiling = VOLUME_CEILING) {
  const cap = typeof ceiling === "number" && Number.isFinite(ceiling) ? Math.min(ceiling, VOLUME_CEILING) : VOLUME_CEILING;
  if (typeof v !== "number" || !Number.isFinite(v)) return 0;
  return Math.min(cap, Math.max(0, v));
}

/* Contract: a fade-in length in seconds, never below MIN_FADE_IN_S. */
function fadeInSeconds(s) {
  return typeof s === "number" && Number.isFinite(s) ? Math.max(MIN_FADE_IN_S, s) : MIN_FADE_IN_S;
}

/* A monotone raised-cosine ramp 0 -> 1 with `points` samples (>= 2), for AudioParam.setValueCurveAtTime: no corner at either end, so no click. */
function fadeInCurve(points = 128) {
  const n = Math.max(2, Math.floor(points));
  return Array.from({ length: n }, (_, i) => 0.5 - 0.5 * Math.cos(Math.PI * (i / (n - 1))));
}

if (typeof module !== "undefined") module.exports = { MIN_ATTACK_MS, MAX_ATTACK_MS, MIN_FADE_IN_S, VOLUME_CEILING, SLEEP_TIMER_MINUTES, NOT_THERAPY, clampAttackMs, clampVolume, fadeInSeconds, fadeInCurve };
