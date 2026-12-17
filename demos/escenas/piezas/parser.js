/* Reads a classical piece written as data and unfolds it into timed notes.
   Pure: text in, notes out. No audio, no DOM, no clock, so it tests in node without mocks (R-0068, SPEC-0068).

   Format (one piece per file; '#' starts a comment line):
     title: ...  composer: ...  published: ...  source: ...      provenance, required (AC1 of R-0068)
     tempo: 60                       quarter notes per minute
     sixteenths-per-bar: 12          a bar's length in sixteenths (12 = 3/4)
     play: 1-31 32-39 1-31 40-47     bar ranges in playing order (repeats and endings)
     [right] / [left]                one section per hand, then lines "bar: t=Note/len t=Note/len ..."
   t is the start in sixteenths from the bar's start; len is the length in sixteenths and may run past
   the bar line (a tie). Note = letter, optional '#' or 'b', octave (C4 = middle C).

   parsePiece(text)      -> { title, composer, published, source, tempo, barLen, play, bars, notes }
                            Throws PieceError (with .line) on any malformed input.
   unfold(piece)         -> notes in playing order: { s, len, midi, hand, bar } with s in sixteenths from the
                            start; len is clipped at the end of the played segment, so a tie never leaks
                            into the next ending.
   Prior art: the "bar: t=pitch/length" layout is a plain-text cousin of the ABC notation's bar lines. */
class PieceError extends Error {
  constructor(message, line) { super(line ? `line ${line}: ${message}` : message); this.name = "PieceError"; this.line = line || 0; }
}

const SEMITONE = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };

/* Note name -> MIDI number, or null when it is not a note. */
function midiOf(text) {
  const m = /^([A-G])([#b]?)(-?\d)$/.exec(text);
  if (!m) return null;
  return 12 * (+m[3] + 1) + SEMITONE[m[1]] + (m[2] === "#" ? 1 : m[2] === "b" ? -1 : 0);
}

function parsePlay(text, line) {
  const play = [];
  for (const part of text.trim().split(/\s+/)) {
    const m = /^(\d+)-(\d+)$/.exec(part);
    if (!m || +m[1] < 1 || +m[2] < +m[1]) throw new PieceError(`bad play range "${part}"`, line);
    play.push([+m[1], +m[2]]);
  }
  if (!play.length) throw new PieceError("play is empty", line);
  return play;
}

function parsePiece(text) {
  const meta = {}, bars = { right: new Map(), left: new Map() };
  let hand = null;
  text.split("\n").forEach((raw, i) => {
    const line = i + 1, s = raw.trim();
    if (!s || s.startsWith("#")) return;
    const sec = /^\[(right|left)\]$/.exec(s);
    if (sec) { hand = sec[1]; return; }
    if (hand === null) {
      const kv = /^([a-z-]+):\s*(.+)$/.exec(s);
      if (!kv) throw new PieceError(`expected "key: value", got "${s}"`, line);
      meta[kv[1]] = kv[2];
      return;
    }
    const head = /^(\d+):\s*(.*)$/.exec(s);
    if (!head) throw new PieceError(`expected "bar: notes", got "${s}"`, line);
    const bar = +head[1];
    if (bars[hand].has(bar)) throw new PieceError(`bar ${bar} appears twice in [${hand}]`, line);
    const list = [];
    for (const tok of head[2].split(/\s+/).filter(Boolean)) {
      const m = /^(\d+)=([A-G][#b]?-?\d)\/(\d+)$/.exec(tok);
      const midi = m && midiOf(m[2]);
      if (!m || midi === null || +m[3] < 1) throw new PieceError(`bad note "${tok}"`, line);
      list.push({ t: +m[1], midi, len: +m[3] });
    }
    bars[hand].set(bar, list);
  });
  for (const key of ["title", "composer", "published", "source", "tempo", "sixteenths-per-bar", "play"]) {
    if (!meta[key]) throw new PieceError(`missing "${key}"`);
  }
  const tempo = +meta.tempo, barLen = +meta["sixteenths-per-bar"];
  if (!(tempo > 0) || !Number.isInteger(barLen) || barLen < 1) throw new PieceError("bad tempo or sixteenths-per-bar");
  const play = parsePlay(meta.play);
  const last = Math.max(0, ...play.map((r) => r[1]));
  for (const h of ["right", "left"]) {
    for (const [bar, notes] of bars[h]) {
      if (bar > last) throw new PieceError(`[${h}] bar ${bar} is past the last played bar ${last}`);
      for (const n of notes) if (n.t >= barLen) throw new PieceError(`[${h}] bar ${bar}: start ${n.t} is outside the bar (${barLen})`);
    }
  }
  return { title: meta.title, composer: meta.composer, published: meta.published, source: meta.source, tempo, barLen, play, bars };
}

function unfold(piece) {
  const out = [];
  let base = 0, bar0 = 0;
  for (const [from, to] of piece.play) {
    const end = base + (to - from + 1) * piece.barLen;
    for (const hand of ["right", "left"]) {
      for (let bar = from; bar <= to; bar++) {
        for (const n of piece.bars[hand].get(bar) || []) {
          const s = base + (bar - from) * piece.barLen + n.t;
          out.push({ s, len: Math.min(n.len, end - s), midi: n.midi, hand, bar: bar0 + (bar - from) + 1 });
        }
      }
    }
    base = end; bar0 += to - from + 1;
  }
  return out.sort((a, b) => a.s - b.s || a.midi - b.midi);
}

if (typeof module !== "undefined") module.exports = { parsePiece, unfold, midiOf, PieceError };
