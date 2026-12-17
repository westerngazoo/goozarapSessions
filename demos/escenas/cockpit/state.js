/* One concern: the single source of truth for every cockpit value (R-0071 / SPEC-0071 §2-3).
   Pure: no DOM, no audio, no storage. Patterns: state container (Redux/Elm-style, no library), Observer (subscribe),
   Memento (snapshot / restore). Restoring replays each value through the same validation as `set`. */
const { CockpitError, checkDeclaration, validate } = require("./schema.js");   /* phase 3 decides how build.sh inlines these for the page */

/* Contract: `controls` is an array of declarations (see schema.js); throws CockpitError if one is malformed or an id repeats.
   Returns { get(id), set(id, v), snapshot(), restore(values), subscribe(fn) }. */
function createState(controls) {
  const byId = new Map(), values = new Map(), subs = new Set();
  for (const c of controls) {
    checkDeclaration(c);
    if (byId.has(c.id)) throw new CockpitError(`control "${c.id}": duplicate id`);
    byId.set(c.id, c); values.set(c.id, c.def);
  }
  const notify = (id, v) => { for (const fn of [...subs]) { try { fn(id, v); } catch (e) { /* one bad listener must not stop the rest */ } } };

  /* Returns true if the value changed. An unknown id, an invalid value or the same value changes nothing and notifies no one. */
  function set(id, v) {
    const c = byId.get(id);
    if (!c) return false;
    const r = validate(c, v);
    if (!r.ok || values.get(id) === r.value) return false;
    values.set(id, r.value); notify(id, r.value);
    return true;
  }

  return {
    get: (id) => values.get(id),
    set,
    snapshot: () => Object.fromEntries(values),
    /* Applies a saved snapshot. Unknown ids (own keys only) and invalid values are rejected; a range above its ceiling is clamped down to it.
       Returns { applied: [ids], rejected: [ids] }. Anything that is not a plain object is a no-op. */
    restore(saved) {
      const applied = [], rejected = [];
      if (saved === null || typeof saved !== "object" || Array.isArray(saved)) return { applied, rejected };
      for (const id of Object.keys(saved)) {
        const c = byId.get(id);
        if (!c) { rejected.push(id); continue; }
        let v = saved[id];
        if (c.kind === "range" && typeof v === "number" && c.ceiling !== undefined && v > c.ceiling && v <= c.max) v = c.ceiling;
        if (validate(c, v).ok) { set(id, v); applied.push(id); } else rejected.push(id);
      }
      return { applied, rejected };
    },
    subscribe(fn) { subs.add(fn); return () => subs.delete(fn); },
  };
}

if (typeof module !== "undefined") module.exports = { createState };
