/* One concern: the deck declaration shared by the four refuge scenes (trinchera, cueva, nave, agujero) (R-0071 phase 5 / SPEC-0071 §2).
   Pure: no DOM, no audio, no storage. Data-driven UI: a scene passes its labels and extra buttons, and gets a config for `mountCockpit`.
   Every control names the engine's existing element (`legacy`), so audio and drawing are unchanged (migration bridge, SPEC-0071 §2). */

const PRESETS = ["orquesta", "camara", "sueno", "espacio", "chip"];
const PRESET_LABELS = { orquesta: "Orquesta", camara: "Cámara", sueno: "Sueño", espacio: "Espacio", chip: "8 bits" };
const NOISES = ["off", "white", "pink", "brown"];
const NOISE_LABELS = { off: "Sin ruido", white: "Blanco", pink: "Rosa", brown: "Café" };
const BAY = [
  { label: "Instrumentos", section: "h-inst" }, { label: "Fourier", section: "h-scope" }, { label: "Grabar", section: "h-rec" },
  { label: "Afuera", section: "h-out" }, { label: "Lo que suena", section: "h-music" },
];

/* Contract: `scene` is the slug (the store key is cockpit:<scene>:configs); `labels` is SCENE.labels (music, chaos, wall are the three faders' names);
   `sleepLabel` names the engine's sleep-mode button (SCENE.sleep.label); `extraActions` are { label, target } buttons added to the "Escena" module (the scene's own button, e.g. the jump), `target` a CSS selector.
   Volume-like ranges carry a `ceiling`: a saved config never restores a louder one (SPEC-0071 §4). Returns a `mountCockpit` config; throws on a missing argument. */
function refugeConfig({ scene, labels, sleepLabel = "Dormir", extraActions = [] }) {
  if (typeof scene !== "string" || !scene) throw new Error("refugeConfig: scene slug required");
  if (!labels || !labels.music || !labels.chaos || !labels.wall) throw new Error("refugeConfig: labels.music, chaos and wall required");
  return {
    scene,
    hide: [".panel"],
    controls: [
      { id: "music", kind: "range", min: 0, max: 1, def: 0.7, ceiling: 0.9, label: labels.music, fmt: "pct", legacy: "#vMusic" },
      { id: "chaos", kind: "range", min: 0, max: 1, def: 0.5, ceiling: 0.9, label: labels.chaos, fmt: "pct", legacy: "#vChaos" },
      { id: "wall", kind: "range", min: 0, max: 1, def: 0.5, label: labels.wall, fmt: "pct", legacy: "#vWall" },
      { id: "noiseLevel", kind: "range", min: 0, max: 1, def: 0.35, ceiling: 0.6, label: "Ruido", fmt: "pct", legacy: "#vNoise" },
      { id: "noise", kind: "choice", options: NOISES, optionLabels: NOISE_LABELS, def: "off", label: "Ruido de fondo", legacy: 'input[name="noise"]' },
      { id: "binaural", kind: "toggle", def: false, label: "Binaural", legacy: "#bin" },
      { id: "preset", kind: "choice", options: PRESETS, optionLabels: PRESET_LABELS, def: "orquesta", label: "Juego de instrumentos", legacy: 'input[name="preset"]' },
      { id: "orch", kind: "toggle", def: false, label: "La melodía cambia de instrumento", legacy: "#orch" },
    ],
    modules: [
      { title: "Mezcla", items: [
        { type: "faders", controls: ["music", "chaos", "wall", "noiseLevel"] },
        { type: "buttons", control: "noise" },
        { type: "toggles", controls: ["binaural"] },
      ] },
      { title: "Música", items: [
        { type: "buttons", control: "preset", title: "Instrumentos" },
        { type: "toggles", controls: ["orch"] },
      ] },
      { title: "Escena", items: [
        { type: "actions", actions: [
          { label: "Pausar", target: "#pause", mirror: true },
          { label: sleepLabel, target: "#pause + .ctl", mirror: true },
          ...extraActions,
        ] },
      ] },
    ],
    bay: BAY,
  };
}

if (typeof module !== "undefined") module.exports = { refugeConfig, PRESETS, NOISES, BAY };
