/* Run with: node --test demos/escenas/piezas/  (build.sh runs it when node is installed). */
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { parsePiece, unfold, midiOf, PieceError } = require("./parser.js");

const META = "title: T\ncomposer: C (1800-1850)\npublished: 1880\nsource: S\ntempo: 60\nsixteenths-per-bar: 12\n";
const mini = (body, play = "1-2") => `${META}play: ${play}\n${body}`;

test("midiOf names notes with middle C = C4 and rejects non-notes", () => {
  assert.equal(midiOf("C4"), 60);
  assert.equal(midiOf("F#5"), 78);
  assert.equal(midiOf("Bb3"), 58);
  assert.equal(midiOf("H4"), null);
  assert.equal(midiOf("C"), null);
});

test("a valid piece parses and unfolds in playing order", () => {
  const p = parsePiece(mini("[right]\n1: 0=C4/4 4=E4/8\n2: 0=G4/12\n[left]\n1: 0=C3/12\n"));
  const u = unfold(p);
  assert.equal(u.length, 4);
  assert.deepEqual(u.map((n) => n.midi), [48, 60, 64, 67]);
  assert.equal(u[3].s, 12);
});

test("repeats and endings unfold, and a tie never leaks into the next ending", () => {
  // bar 1 is played twice; bar 2 is the first ending (ties past its end), bar 3 the second.
  const p = parsePiece(mini("[right]\n1: 0=C4/4\n2: 0=D4/48\n3: 0=E4/4\n", "1-2 1-1 3-3"));
  const u = unfold(p);
  assert.deepEqual(u.map((n) => [n.s, n.midi]), [[0, 60], [12, 62], [24, 60], [36, 64]]);
  assert.equal(u[1].len, 12, "the tied D is cut at the end of its segment");
  assert.equal(Math.max(...u.map((n) => n.bar)), 4);
});

test("malformed input is rejected with the line", () => {
  const bad = (body, re) => assert.throws(() => parsePiece(mini(body)), (e) => e instanceof PieceError && re.test(e.message));
  bad("[right]\n1: 0=H4/4\n", /line 9.*bad note/);
  bad("[right]\n1: 0=C4/0\n", /bad note/);
  bad("[right]\n1: 12=C4/4\n", /outside the bar/);
  bad("[right]\n1: 0=C4/4\n1: 0=D4/4\n", /appears twice/);
  bad("[right]\n9: 0=C4/4\n", /past the last played bar/);
  bad("[right]\nnot a bar\n", /expected "bar: notes"/);
  assert.throws(() => parsePiece(META + "[right]\n"), /missing "play"/);
  assert.throws(() => parsePiece(mini("", "3-1")), /bad play range/);
  assert.throws(() => parsePiece(mini("").replace("source: S\n", "")), /missing "source"/);
});

test("every shipped piece has provenance and the expected size", () => {
  const expected = { "gymnopedie-1.txt": { bars: 78, notes: 447 } };
  const files = fs.readdirSync(__dirname).filter((f) => f.endsWith(".txt"));
  assert.deepEqual(files.sort(), Object.keys(expected).sort(), "add new pieces to the expected table");
  for (const f of files) {
    const p = parsePiece(fs.readFileSync(path.join(__dirname, f), "utf8"));
    const u = unfold(p);
    assert.equal(u.length, expected[f].notes, f);
    assert.equal(Math.max(...u.map((n) => n.bar)), expected[f].bars, f);
    assert.match(p.source, /public domain/i, f);
    const died = +/-(\d{4})\)/.exec(p.composer)[1];
    assert.ok(died + 100 < new Date().getFullYear(), `${f}: the composer's life + 100 years must be over (R-0068 AC1)`);
  }
});

test("shipped Gymnopédie: every note is playable and none runs past the end", () => {
  const p = parsePiece(fs.readFileSync(path.join(__dirname, "gymnopedie-1.txt"), "utf8"));
  const u = unfold(p), end = 78 * p.barLen;
  for (const n of u) {
    assert.ok(n.midi >= 28 && n.midi <= 100, `pitch ${n.midi}`);
    assert.ok(n.len >= 1 && n.s + n.len <= end, `note at ${n.s} len ${n.len}`);
  }
});
