#!/usr/bin/env python3
"""Turns a Standard MIDI file made from a public-domain score into the note sections of a piece file
(see parser.js for the format). One-off helper: run it once per piece and review the diff against the score.

Usage: midi_to_piece.py FILE.mid SIXTEENTHS_PER_BAR   (track 1 = right hand, track 2 = left hand)
Standard library only. Notes are quantised to sixteenths; a note's length may cross bar lines (ties)."""
import struct, sys

NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]

def vlq(b, i):
    v = 0
    while True:
        c = b[i]; i += 1; v = (v << 7) | (c & 0x7F)
        if not c & 0x80:
            return v, i

def read_tracks(data):
    if data[:4] != b"MThd":
        sys.exit("not a MIDI file")
    _, ntracks, division = struct.unpack(">HHH", data[8:14])
    pos, tracks = 14, []
    for _ in range(ntracks):
        if data[pos:pos + 4] != b"MTrk":
            sys.exit("bad track header")
        length = struct.unpack(">I", data[pos + 4:pos + 8])[0]
        body, pos = data[pos + 8:pos + 8 + length], pos + 8 + length
        i = t = 0; running = None; open_notes = {}; notes = []
        while i < len(body):
            delta, i = vlq(body, i); t += delta; status = body[i]
            if status == 0xFF:
                n, j = vlq(body, i + 2); i = j + n; continue
            if status in (0xF0, 0xF7):
                n, j = vlq(body, i + 1); i = j + n; continue
            if status & 0x80:
                running = status; i += 1
            kind = running & 0xF0; size = 1 if kind in (0xC0, 0xD0) else 2
            a = body[i:i + size]; i += size
            if kind == 0x90 and a[1] > 0:
                open_notes[a[0]] = t
            elif kind == 0x80 or (kind == 0x90 and a[1] == 0):
                if a[0] in open_notes:
                    notes.append((open_notes.pop(a[0]), t, a[0]))
        tracks.append(notes)
    return division, tracks

def name(m):
    return f"{NAMES[m % 12]}{m // 12 - 1}"

def main():
    path, bar_len = sys.argv[1], int(sys.argv[2])
    division, tracks = read_tracks(open(path, "rb").read())
    tick = division // 4  # ticks per sixteenth
    for label, notes in (("right", tracks[1]), ("left", tracks[2])):
        bars = {}
        for start, end, midi in sorted(notes):
            s, e = round(start / tick), round(end / tick)
            bars.setdefault(s // bar_len + 1, []).append(f"{s % bar_len}={name(midi)}/{max(1, e - s)}")
        print(f"[{label}]")
        for bar in sorted(bars):
            print(f"{bar}: " + " ".join(bars[bar]))
        print()

main()
