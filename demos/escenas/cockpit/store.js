/* One concern: named saved configurations, the only code that touches storage (R-0071 / SPEC-0071 §4).
   Storage is injected (a localStorage-like { getItem, setItem }), so tests use memory and the page passes localStorage.
   The stored text is UNTRUSTED: anything unparsable, of another shape or version reads as empty, and bad entries are skipped.
   Values are not validated here (the state does that on restore); this layer only guarantees the shape. */
const MAX_CONFIGS = 24, MAX_NAME = 32, VERSION = 1;
const isPlain = (x) => x !== null && typeof x === "object" && !Array.isArray(x);
const cleanName = (n) => (typeof n === "string" && n.trim() && n.trim().length <= MAX_NAME ? n.trim() : null);

/* One store per scene. Contract: never throws; a failing storage reads as empty and a save then returns { ok: false }. */
function createStore(storage, scene) {
  const key = `cockpit:${scene}:configs`;
  function read() {
    try {
      const o = JSON.parse(storage.getItem(key));
      if (!isPlain(o) || o.v !== VERSION || !Array.isArray(o.configs) || o.configs.length > MAX_CONFIGS) return [];
      return o.configs.filter((c) => isPlain(c) && cleanName(c.name) !== null && isPlain(c.values)).map((c) => ({ name: cleanName(c.name), values: c.values }));
    } catch (e) { return []; }
  }
  function write(configs) {
    try { storage.setItem(key, JSON.stringify({ v: VERSION, configs })); return { ok: true }; } catch (e) { return { ok: false, reason: "storage" }; }
  }
  return {
    list: () => read().map((c) => c.name),
    load: (name) => { const c = read().find((x) => x.name === cleanName(name)); return c ? { ...c.values } : null; },
    save(name, values) {
      const n = cleanName(name);
      if (n === null) return { ok: false, reason: "name" };
      if (!isPlain(values)) return { ok: false, reason: "values" };
      const all = read(), i = all.findIndex((c) => c.name === n);
      if (i < 0 && all.length >= MAX_CONFIGS) return { ok: false, reason: "full" };
      if (i < 0) all.push({ name: n, values }); else all[i] = { name: n, values };
      return write(all);
    },
    remove(name) {
      const n = cleanName(name), all = read(), rest = all.filter((c) => c.name !== n);
      if (n === null || rest.length === all.length) return false;
      return write(rest).ok;
    },
  };
}

/* The page's storage: localStorage, but a blocked one (private mode, disabled cookies) reads as empty and a save reports failure. */
const browserStorage = () => ({ getItem: (k) => { try { return localStorage.getItem(k); } catch (e) { return null; } }, setItem: (k, v) => localStorage.setItem(k, v) });

if (typeof module !== "undefined") module.exports = { browserStorage, createStore, MAX_CONFIGS, MAX_NAME, VERSION };
