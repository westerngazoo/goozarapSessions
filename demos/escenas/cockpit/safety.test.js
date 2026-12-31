/* R-0071 phase 4: the safety defaults are pure clamps; a hostile value must land on the safe side. */
const test = require("node:test");
const assert = require("node:assert/strict");
const S = require("./safety.js");

test("attack is never below the minimum, whatever comes in", () => {
  assert.equal(S.clampAttackMs(80), 80);
  for (const bad of [0, -5, 49.9, NaN, Infinity, -Infinity, "80", null, undefined, {}, [80]]) {
    const r = S.clampAttackMs(bad);
    assert.ok(Number.isFinite(r) && r >= S.MIN_ATTACK_MS && r <= S.MAX_ATTACK_MS, String(bad));
  }
  assert.equal(S.clampAttackMs(1e9), S.MAX_ATTACK_MS);
});

test("volume is capped by the ceiling and a caller cannot raise the ceiling", () => {
  assert.equal(S.clampVolume(0.5), 0.5);
  assert.equal(S.clampVolume(1), S.VOLUME_CEILING);
  assert.equal(S.clampVolume(0.6, 0.4), 0.4);
  assert.equal(S.clampVolume(1, 5), S.VOLUME_CEILING);
  for (const bad of [NaN, "1", null, undefined, -1, Infinity]) assert.ok(S.clampVolume(bad) <= S.VOLUME_CEILING && S.clampVolume(bad) >= 0, String(bad));
  assert.equal(S.clampVolume(NaN), 0);
});

test("fade-in is at least ten seconds", () => {
  assert.equal(S.fadeInSeconds(30), 30);
  for (const bad of [0, 1, -3, NaN, "20", undefined]) assert.equal(S.fadeInSeconds(bad), S.MIN_FADE_IN_S);
});

test("the fade-in curve is monotone, starts at 0 and ends at 1", () => {
  for (const n of [2, 3, 128, 0, -4, 2.7]) {
    const c = S.fadeInCurve(n);
    assert.ok(c.length >= 2);
    assert.equal(c[0], 0); assert.ok(Math.abs(c[c.length - 1] - 1) < 1e-12);
    for (let i = 1; i < c.length; i++) assert.ok(c[i] >= c[i - 1]);
  }
});

test("the notice is a disclaimer, with no therapeutic claim", () => {
  assert.match(S.NOT_THERAPY, /no es terapia/);
  assert.doesNotMatch(S.NOT_THERAPY, /cura|trata(miento)? (de|para)|reduce (la )?ansiedad|mejora (el )?sue/i);
});
