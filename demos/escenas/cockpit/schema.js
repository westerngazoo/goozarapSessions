/* One concern: what a cockpit control is, and whether a value is a valid one (R-0071 / SPEC-0071 §2).
   Pure: no DOM, no audio, no storage. Data-driven UI: the same declaration renders, validates and names a control.
   Kinds: "range" {min,max,def,ceiling?}, "choice" {options,def}, "toggle" {def}.
   `ceiling` (range only) is the highest value a saved configuration may restore (a config must never be a way to a loud sound). */

class CockpitError extends Error {
  constructor(message) { super(message); this.name = "CockpitError"; }
}

/* Throws CockpitError when a declaration is malformed. Called once, when the state is created. */
function checkDeclaration(c) {
  const fail = (why) => { throw new CockpitError(`control "${c && c.id}": ${why}`); };
  if (!c || typeof c.id !== "string" || !c.id) fail("needs a string id");
  if (c.kind === "range") {
    if (![c.min, c.max, c.def].every(Number.isFinite) || c.min >= c.max) fail("range needs finite min < max and a def");
    if (c.def < c.min || c.def > c.max) fail("def is outside the range");
    if (c.ceiling !== undefined && !(Number.isFinite(c.ceiling) && c.ceiling >= c.min && c.ceiling <= c.max)) fail("ceiling is outside the range");
  } else if (c.kind === "choice") {
    if (!Array.isArray(c.options) || c.options.length === 0) fail("choice needs options");
    if (!c.options.includes(c.def)) fail("def is not one of the options");
  } else if (c.kind === "toggle") {
    if (typeof c.def !== "boolean") fail("toggle needs a boolean def");
  } else fail(`unknown kind ${String(c.kind)}`);
}

/* → { ok: true, value } or { ok: false }. Strict: nothing is coerced or clamped here. */
function validate(c, v) {
  if (c.kind === "range") return typeof v === "number" && Number.isFinite(v) && v >= c.min && v <= c.max ? { ok: true, value: v } : { ok: false };
  if (c.kind === "choice") return c.options.includes(v) ? { ok: true, value: v } : { ok: false };
  if (c.kind === "toggle") return typeof v === "boolean" ? { ok: true, value: v } : { ok: false };
  return { ok: false };
}

if (typeof module !== "undefined") module.exports = { CockpitError, checkDeclaration, validate };
