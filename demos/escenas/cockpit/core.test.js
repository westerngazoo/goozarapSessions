/* Tests for the cockpit core (R-0071 / SPEC-0071 §6.1-2): schema, state and the saved-config store.
   Run: node --test demos/escenas/cockpit/core.test.js  (no DOM, no audio, no storage: all injected). */
const test = require("node:test");
const assert = require("node:assert/strict");
const { validate, CockpitError } = require("./schema.js");
const { createState } = require("./state.js");
const { createStore, MAX_CONFIGS, MAX_NAME } = require("./store.js");
const { refugeConfig, PRESETS } = require("./refuge.js");

const CONTROLS = [
  { id: "vol", kind: "range", min: 0, max: 1, def: 0.5, ceiling: 0.8 },
  { id: "mode", kind: "choice", options: ["blues", "clasicas", "estudio"], def: "blues" },
  { id: "bell", kind: "toggle", def: true },
];
const memory = () => { const m = new Map(); return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, x) => { m.set(k, x); }, poison: (x) => { m.set("cockpit:foco:configs", x); } }; };

test("schema: a valid value of each kind is accepted", () => {
  assert.deepEqual(validate(CONTROLS[0], 0.3), { ok: true, value: 0.3 });
  assert.deepEqual(validate(CONTROLS[1], "estudio"), { ok: true, value: "estudio" });
  assert.deepEqual(validate(CONTROLS[2], false), { ok: true, value: false });
});

test("schema: wrong kind, out of range, NaN and unknown options are rejected", () => {
  for (const [c, v] of [[CONTROLS[0], 1.5], [CONTROLS[0], -0.1], [CONTROLS[0], NaN], [CONTROLS[0], "0.5"], [CONTROLS[0], Infinity],
    [CONTROLS[1], "techno"], [CONTROLS[1], 3], [CONTROLS[2], "yes"], [CONTROLS[2], 1]]) {
    assert.equal(validate(c, v).ok, false, `${c.id} ${String(v)}`);
  }
});

test("schema: a malformed declaration throws, naming the control", () => {
  assert.throws(() => createState([{ id: "x", kind: "range", min: 1, max: 0, def: 0 }]), (e) => e instanceof CockpitError && /x/.test(e.message));
  assert.throws(() => createState([{ id: "y", kind: "choice", options: [], def: "a" }]), CockpitError);
  assert.throws(() => createState([{ id: "z", kind: "toggle", def: 1 }]), CockpitError);
  assert.throws(() => createState([CONTROLS[2], CONTROLS[2]]), /duplicate/);
});

test("state: starts at the defaults; set changes and notifies once; the same value does not notify", () => {
  const s = createState(CONTROLS), seen = [];
  assert.deepEqual(s.snapshot(), { vol: 0.5, mode: "blues", bell: true });
  s.subscribe((id, v) => seen.push([id, v]));
  assert.equal(s.set("mode", "estudio"), true);
  assert.equal(s.set("mode", "estudio"), false);
  assert.deepEqual(seen, [["mode", "estudio"]]);
  assert.equal(s.get("mode"), "estudio");
});

test("state: an invalid set or an unknown id changes nothing", () => {
  const s = createState(CONTROLS), seen = [];
  s.subscribe(() => seen.push(1));
  assert.equal(s.set("vol", 7), false);
  assert.equal(s.set("nope", 1), false);
  assert.equal(s.get("vol"), 0.5);
  assert.equal(seen.length, 0);
});

test("state: unsubscribe stops the callbacks; a throwing subscriber does not stop the others", () => {
  const s = createState(CONTROLS); let a = 0, b = 0;
  const off = s.subscribe(() => { a++; });
  s.subscribe(() => { throw new Error("boom"); });
  s.subscribe(() => { b++; });
  s.set("bell", false); off(); s.set("bell", true);
  assert.deepEqual([a, b], [1, 2]);
});

test("state: snapshot then restore round-trips", () => {
  const s = createState(CONTROLS);
  s.set("vol", 0.2); s.set("mode", "clasicas"); const snap = s.snapshot();
  s.set("vol", 0.7); s.set("mode", "blues");
  const r = s.restore(snap);
  assert.deepEqual(s.snapshot(), snap);
  assert.equal(r.rejected.length, 0);
});

test("state (adversarial): restore drops unknown ids, wrong types and out-of-range values, and clamps to the ceiling", () => {
  const s = createState(CONTROLS);
  const r = s.restore({ vol: 0.95, mode: "dubstep", bell: "x", ghost: 1, __proto__: { vol: 0 }, constructor: 5 });
  assert.equal(s.get("vol"), 0.8, "volume clamped to the scene ceiling, never above");
  assert.equal(s.get("mode"), "blues");
  assert.equal(s.get("bell"), true);
  assert.deepEqual(r.rejected.sort(), ["bell", "constructor", "ghost", "mode"].sort());
});

test("state (adversarial): restore of non-objects is a no-op", () => {
  const s = createState(CONTROLS);
  for (const bad of [null, undefined, 3, "x", [1, 2]]) assert.deepEqual(s.restore(bad).applied, []);
  assert.equal(s.get("vol"), 0.5);
});

test("store: save, list, load and remove by name; survives a new store over the same storage", () => {
  const mem = memory(), a = createStore(mem, "foco");
  assert.equal(a.save("Lluvia y lofi", { vol: 0.3 }).ok, true);
  assert.equal(a.save("Otra", { vol: 0.4 }).ok, true);
  const b = createStore(mem, "foco");
  assert.deepEqual(b.list(), ["Lluvia y lofi", "Otra"]);
  assert.deepEqual(b.load("Otra"), { vol: 0.4 });
  assert.equal(b.remove("Otra"), true);
  assert.deepEqual(b.list(), ["Lluvia y lofi"]);
  assert.equal(b.load("Otra"), null);
});

test("store: saving an existing name overwrites it; scenes are separate", () => {
  const mem = memory(), foco = createStore(mem, "foco"), nave = createStore(mem, "nave");
  foco.save("x", { vol: 0.1 }); foco.save("x", { vol: 0.2 }); nave.save("x", { vol: 0.9 });
  assert.deepEqual(foco.load("x"), { vol: 0.2 });
  assert.deepEqual(nave.load("x"), { vol: 0.9 });
  assert.equal(foco.list().length, 1);
});

test("store: rejects empty, over-long and non-string names, and a full list", () => {
  const s = createStore(memory(), "foco");
  assert.equal(s.save("", {}).ok, false);
  assert.equal(s.save("   ", {}).ok, false);
  assert.equal(s.save("x".repeat(MAX_NAME + 1), {}).ok, false);
  assert.equal(s.save(42, {}).ok, false);
  for (let i = 0; i < MAX_CONFIGS; i++) assert.equal(s.save("c" + i, {}).ok, true);
  assert.equal(s.save("one too many", {}).ok, false);
  assert.equal(s.save("c0", { vol: 1 }).ok, true, "overwriting is still allowed when full");
});

test("store (adversarial): corrupt JSON, wrong shapes, a newer version and a huge list read as empty and are not applied", () => {
  const mem = memory(), s = createStore(mem, "foco");
  for (const raw of ["{not json", "null", "[]", '"x"', JSON.stringify({ v: 2, configs: [{ name: "n", values: {} }] }),
    JSON.stringify({ v: 1, configs: "no" }), JSON.stringify({ v: 1, configs: Array.from({ length: 1000 }, (_, i) => ({ name: "n" + i, values: {} })) })]) {
    mem.poison(raw);
    assert.deepEqual(s.list(), [], raw.slice(0, 30));
  }
});

test("store (adversarial): entries with bad names or values are skipped, the good ones kept; names stay text", () => {
  const mem = memory(), s = createStore(mem, "foco");
  mem.poison(JSON.stringify({ v: 1, configs: [{ name: "<img src=x onerror=alert(1)>", values: { vol: 0.1 } }, { name: 5, values: {} }, { name: "ok", values: "no" }, { name: "fine", values: { vol: 0.2 } }] }));
  assert.deepEqual(s.list(), ["<img src=x onerror=alert(1)>", "fine"], "markup is just a string here; the view inserts it as text");
  assert.equal(s.load("ok"), null);
});

test("store: a storage that throws reads as empty and reports a failed save instead of throwing", () => {
  const boom = { getItem: () => { throw new Error("denied"); }, setItem: () => { throw new Error("full"); } };
  const s = createStore(boom, "foco");
  assert.deepEqual(s.list(), []);
  assert.equal(s.save("x", {}).ok, false);
});

const LABELS = { music: "Gramófono", chaos: "Caos", wall: "Muro" };

test("refuge: the shared declaration builds a valid state, every module item names a declared control", () => {
  const cfg = refugeConfig({ scene: "trinchera", labels: LABELS, extraActions: [{ label: "Saltar", target: "#warpBtn" }] });
  const state = createState(cfg.controls), ids = new Set(cfg.controls.map((c) => c.id));
  assert.equal(state.get("preset"), "orquesta");
  const used = cfg.modules.flatMap((m) => m.items.flatMap((i) => (i.control ? [i.control] : i.controls || [])));
  for (const id of used) assert.ok(ids.has(id), id);
  assert.ok(cfg.controls.every((c) => c.legacy), "every control drives a legacy element");
  assert.deepEqual(cfg.controls.find((c) => c.id === "preset").options, PRESETS);
  assert.equal(cfg.modules.at(-1).items[0].actions.at(-1).target, "#warpBtn");
});

test("refuge: a saved config cannot restore a volume-like control above its ceiling, nor an unknown preset", () => {
  const state = createState(refugeConfig({ scene: "cueva", labels: LABELS }).controls);
  const r = state.restore({ music: 1, chaos: 1, noiseLevel: 1, preset: "<img onerror=x>", wall: 1 });
  assert.equal(state.get("music"), 0.9); assert.equal(state.get("chaos"), 0.9); assert.equal(state.get("noiseLevel"), 0.6);
  assert.equal(state.get("wall"), 1); assert.deepEqual(r.rejected, ["preset"]);
});

test("refuge: a missing scene or label is rejected", () => {
  assert.throws(() => refugeConfig({ scene: "", labels: LABELS }), /scene/);
  assert.throws(() => refugeConfig({ scene: "nave", labels: { music: "a" } }), /labels/);
});
