/* R-0071 phase 4: presets are data, so the tests are about the data (valid table, rejected rows) and the two rules that bind it to the state. */
const test = require("node:test");
const assert = require("node:assert/strict");
const { createState } = require("./state.js");
const { MIN_ATTACK_MS } = require("./safety.js");
const P = require("./presets.js");

/* A fixture for the engine's instrument catalog (the page builds the real one from its library). */
const IDS = { melodia: ["flauta", "piano", "epiano", "campanas", "cuerdas", "ninguno"], alberti: ["piano", "arpa", "ninguno"], colchon: ["cuerdas", "ninguno"], bajo: ["contrabajo", "ninguno"], percusion: ["ninguno"] };
const instruments = Object.fromEntries(Object.entries(IDS).map(([r, ids]) => [r, { ids, labels: Object.fromEntries(ids.map((i) => [i, i])) }]));
const good = () => structuredClone(P.PRESETS.find((p) => p.id === "nocturno"));
const rejects = (mut) => { const p = good(); mut(p); return !P.validatePreset(p, IDS).ok; };

test("the eight archetypes are all there, unique, and valid", () => {
  assert.deepEqual(P.PRESETS.map((p) => p.id), ["nana", "nocturno", "estudio", "pad", "campanillas", "respiracion", "ruido", "silencio"]);
  assert.equal(new Set(P.PRESETS.map((p) => p.id)).size, 8);
  for (const p of P.PRESETS) assert.deepEqual(P.validatePreset(p, IDS), { ok: true }, p.id);
});

test("every shipped preset respects the safety defaults", () => {
  for (const p of P.PRESETS) {
    assert.ok(p.attackMs >= MIN_ATTACK_MS, p.id);
    assert.ok(p.bpm >= 48 && p.bpm <= 84, p.id);
    if (p.baby) assert.equal(p.noise, "off", p.id);
  }
  assert.equal(P.PRESETS.filter((p) => p.noise !== "off").map((p) => p.id).join(), "ruido");   /* noise only where the preset is about noise */
  assert.ok(P.PRESETS.find((p) => p.id === "nana").baby);
});

test("invalid presets are rejected", () => {
  assert.ok(rejects((p) => { p.bpm = 200; }));
  assert.ok(rejects((p) => { p.bpm = NaN; }));
  assert.ok(rejects((p) => { p.attackMs = 10; }), "attack below the minimum");
  assert.ok(rejects((p) => { p.attackMs = "80"; }));
  assert.ok(rejects((p) => { p.noise = "violet"; }));
  assert.ok(rejects((p) => { p.baby = true; p.noise = "pink"; }), "noise in a baby preset");
  assert.ok(rejects((p) => { p.instrumentByRole.melodia = "tuba"; }));
  assert.ok(rejects((p) => { delete p.instrumentByRole.bajo; }));
  assert.ok(rejects((p) => { p.phrases[0].pop(); }), "11 bars");
  assert.ok(rejects((p) => { p.phrases[0][0] = [[0, 6, 6], [4, 5, 4]]; }), "overlapping notes");
  assert.ok(rejects((p) => { p.phrases[0][0] = [[6, 6, 4]]; }), "note runs past the bar");
  assert.ok(rejects((p) => { p.phrases[0][0] = [[0, 7, 2]]; }), "note outside the scale");
  assert.ok(rejects((p) => { p.phrases[0][0] = [[0, 6, 0]]; }), "zero length");
  assert.ok(rejects((p) => { p.phrases = Array.from({ length: 9 }, () => p.phrases[0]); }), "too many phrases");
  assert.ok(rejects((p) => { p.id = "<img src=x>"; }));
  assert.ok(rejects((p) => { p.name = "x".repeat(33); }));
  assert.ok(rejects((p) => { p.scale = [0, 99]; }));
});

test("adversarial input never throws", () => {
  for (const x of [null, undefined, 5, "x", [], () => 1, JSON.parse('{"__proto__":{"bpm":60}}'), { phrases: "no", instrumentByRole: 3 }]) {
    assert.equal(P.validatePreset(x, IDS).ok, false);
    assert.equal(P.validatePreset(x, null).ok, false);
  }
  assert.equal(P.validatePreset(good(), {}).ok, false, "an empty catalog accepts nothing");
  const huge = good(); huge.phrases[0][0] = Array.from({ length: 1e5 }, () => [0, 6, 1]);
  assert.equal(P.validatePreset(huge, IDS).ok, false);
});

test("usablePresets drops a broken row and keeps the rest", () => {
  const broken = good(); broken.bpm = 500;
  assert.equal(P.usablePresets([...P.PRESETS, broken], IDS).length, 8);
});

const build = () => {
  const controls = [{ id: "mode", kind: "choice", options: ["sinfonia", "clasicas", "estudio"], def: "clasicas" },
    { id: "noise", kind: "choice", options: ["off", "white", "pink", "brown"], def: "off" }, { id: "noiseLevel", kind: "range", min: 0, max: 1, def: 0.35, ceiling: 0.6 },
    ...P.presetControls(P.PRESETS, instruments)];
  const state = createState(controls); P.wirePresets(state, P.PRESETS); return state;
};

test("the controls built from the table are valid declarations, with the attack floor in the schema", () => {
  const s = build();
  assert.equal(s.set("attackMs", 0), false);
  assert.equal(s.set("attackMs", 49), false);
  assert.equal(s.set("attackMs", 120), true);
  assert.equal(s.set("bpm", 200), false);
  assert.equal(s.set("preset", "no-such"), false);
});

test("choosing a preset sets its values, and a later override sticks", () => {
  const s = build();
  s.set("preset", "nocturno");
  assert.equal(s.get("mode"), "sinfonia"); assert.equal(s.get("bpm"), 62); assert.equal(s.get("attackMs"), 80);
  assert.equal(s.get("inst_melodia"), "piano"); assert.equal(s.get("inst_alberti"), "arpa"); assert.equal(s.get("babySafe"), false);
  s.set("inst_melodia", "flauta"); s.set("bpm", 70);
  assert.equal(s.get("preset"), "nocturno"); assert.equal(s.get("inst_melodia"), "flauta"); assert.equal(s.get("bpm"), 70);
});

test("a config saved with overrides restores them (snapshot -> fresh state -> restore)", () => {
  const a = build(); a.set("preset", "estudio"); a.set("inst_melodia", "campanas"); a.set("attackMs", 300);
  const b = build(); const r = b.restore(JSON.parse(JSON.stringify(a.snapshot())));
  assert.deepEqual(r.rejected, []);
  assert.deepEqual(b.snapshot(), a.snapshot());
});

test("a tampered config cannot lower the attack, add noise to the baby mode or name an unknown instrument", () => {
  const s = build();
  const r = s.restore({ attackMs: 1, bpm: 9999, inst_bajo: "tuba", babySafe: true, noise: "white", noiseLevel: 0.9, extra: 1 });
  assert.deepEqual(r.rejected.sort(), ["attackMs", "bpm", "extra", "inst_bajo"]);
  assert.equal(s.get("noise"), "off"); assert.equal(s.get("babySafe"), true);
  assert.equal(s.get("noiseLevel"), 0.6, "clamped to its ceiling");
  assert.ok(s.get("attackMs") >= MIN_ATTACK_MS);
});

test("the baby rule holds in both orders and for the baby preset", () => {
  const s = build();
  s.set("noise", "pink"); s.set("babySafe", true);
  assert.equal(s.get("noise"), "off");
  s.set("noise", "brown"); assert.equal(s.get("noise"), "off");
  s.set("babySafe", false); s.set("noise", "brown"); assert.equal(s.get("noise"), "brown");
  s.set("preset", "nana"); assert.equal(s.get("babySafe"), true); assert.equal(s.get("noise"), "off");
  s.set("preset", "ruido"); assert.equal(s.get("babySafe"), false); assert.equal(s.get("noise"), "pink"); assert.equal(s.get("noiseLevel"), 0.2);
});
