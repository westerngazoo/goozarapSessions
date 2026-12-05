# SPEC-0056 — Physical-model flute and plucked strings

- **Status:** Accepted
- **Realizes:** R-0056
- **Author:** Claude (owner: Gustavo Delgadillo)
- **Created:** 2026-12-04
- **Depends on:** SPEC-0054, SPEC-0055
- **Module(s):** `crates/gooz-physical` (new `flute.rs`, `plucked.rs`;
  `body.rs` gains guitar and harp bodies); `crates/gooz-physical-wasm`
  (kinds 4 flute, 5 harp, 6 guitar); `demos/trinchera/`

## 1. Motivation

Realize R-0056 with the two missing exciters, reusing everything R-0054
and R-0055 built: the Lagrange delay, the linear-phase loss, the
performer and note queue, the soft clip and ring-out gate, the bridge.

## 2. Design

### Flute (`flute.rs`) — jet drive

After Cook's STK `Flute` (Cook 1992, "A meta-wind-instrument physical
model") and Fletcher & Rossing (*The Physics of Musical Instruments*,
ch. 16). Two delays: the **bore** (open at both ends: reflections invert
at each end, so the round trip is the full period and every harmonic
fits) and the **jet** (the air sheet crossing from the lip to the edge,
`L_jet ≈ 0.32·L_bore`, set by the player's lips).

```text
breath   = effort · p(d) · (1 + ν·noise[n]) + vibrato
b        = DCblock( LinearPhase3( bore.out ) )      reflection from the open end
jet.in  ← breath − r_jet · b                         the jet is deflected by the bore's flow
x        = jet.out
bore.in ← x·(x² − 1) + r_end · b                     jet table: the jet splits at the edge (cubic sigmoid)
y        = bore.out
```

`r_jet = r_end = 0.5`, `ν ≈ 0.1` (a flute is breathy), dynamics map to
pressure `p ∈ [0.7, 0.95]`; the overblowing test (AC3) drives `p` far
higher. Tuning: the bore's delay is set to the period minus the loss
filter's (exact, linear-phase) delay and the DC blocker's phase delay at
`f`; the jet path's contribution to the oscillation frequency is
measured in the first Green run and compensated if needed (recorded as an
amendment, as in SPEC-0054). Range C4 (261.6 Hz) – C7 (2093 Hz).

### Plucked strings (`plucked.rs`) — extended Karplus–Strong

After Jaffe & Smith, "Extensions of the Karplus–Strong plucked-string
algorithm" (CMJ 1983) and Karjalainen, Välimäki & Tolonen (CMJ 1998).

- **Loop:** one Lagrange delay of `L = P − τ_loss` with the linear-phase
  three-tap loss (`b`, `g` per preset), so tuning is exact (SPEC-0054
  amendment 1).
- **Excitation** at each pluck, written into the loop: a deterministic
  noise burst (xorshift, seeded per note) shaped by
  1. a **pick-position comb** `1 − z^(−⌊βL⌋)` — plucking at `β` of the
     length cancels every `1/β`-th partial (AC4);
  2. a **dynamics low-pass** (one-pole, brighter when louder: AC6).
  The burst is added over one period, so plucking a ringing string mixes
  with what is already there (a real re-pluck).
- **Decay:** per-period loss `g` from the preset's T60 at a reference
  pitch; higher notes make more round trips per second, so they decay
  faster (AC5) — physics, not a rule.
- **Damping:** at a note's end the loop gain drops to `g_damp` (the hand
  on the string) for the release time: ≥ 40 dB within 0.25 s.
- **Bends (guitar only):** a glide retunes the loop length as on the
  other instruments; the harp rejects `glide_secs > 0` with
  `PhysicalError::GlideNotSupported`.
- **Body:** the modal bank of `body.rs` with new mode tables — nylon
  guitar (air A0 ≈ 100 Hz, top T(1,1) ≈ 200 Hz, ≈ 400 Hz; after Rossing &
  Fletcher) and harp soundboard (broad modes, low Q).

| Preset | Range | Pick `β` | Notes |
|--------|-------|---------|-------|
| Harp | C2 (65.4 Hz) – G7 (3136 Hz) | 0.5 (plucked mid-string, round tone) | long decay, no bends |
| Nylon guitar | E2 (82.4 Hz) – B5 (987.8 Hz) | 0.18 (near the bridge) | shorter decay, bends allowed |

### Bridge and demo

- `gooz-physical-wasm` kinds: 4 flute, 5 harp, 6 guitar (the error-code
  table gains `GlideNotSupported`).
- Demo: "Flauta (física)" in the melody role and in the melody rotation;
  "Arpa (física)" and "Guitarra (física)" in the Alberti role, each on
  four round-robin voices so arpeggio notes ring over each other; new
  "Sueño" preset (flute, harp, physical strings, contrabass). The
  worklet's voice count goes from 8 to 16 (output buffer 16 × 128).

## 3. Code outline

```rust
// plucked.rs, the per-sample loop
fn tick(&mut self) -> f64 {
    let c = self.perf.next();
    if c.onset { self.pluck(c.hz, c.dynamics); }          // write the shaped burst into the loop
    self.line.set_delay(self.sr / c.hz - self.loss.phase_delay());
    let g = if c.effort > 0.0 { self.g } else { self.g_damp };
    let y = self.line.out();
    self.line.push(g * self.loss.process(y) + self.excite.next());
    self.gate.process(self.gain * self.body.process(y), c.effort)
}
```

## 4. Non-goals

Brass, timpani, piano; polyphony inside a voice; extended techniques.

## 5. Open questions

None. R-0056 §5 settled on its recommendations.

## 6. Acceptance criteria mapping

- **AC1** → flute at 4 pitches across C4–C7 (window on the sustain);
  harp and guitar at 4 pitches each (window 0.05–0.55 s after the
  pluck): fundamental within ±3 cents.
- **AC2** → flute 293.7 Hz: `A₂ − A₁ > −15 dB`; noise floor between
  partials 2 and 3 at least 20 dB above the clarinet's at the same pitch.
- **AC3** → flute 293.7 Hz with pressure range `(1.6, 1.6)`: strongest
  low peak at 587.4 Hz within ±10 cents.
- **AC4** → guitar (body off) with `β = 0.25`, 196 Hz: `A₄` and `A₈` each
  ≥ 20 dB below the mean of their neighbours.
- **AC5** → harp at 98 Hz and 784 Hz: envelope (50 ms RMS) monotonic after
  the attack; T60 at 784 Hz < T60 at 98 Hz; 0.25 s after a note's end the
  RMS is ≥ 40 dB below its level at the end.
- **AC6** → centroid at `d = 1.0` ≥ 1.10 × at `d = 0.2` for flute and guitar.
- **AC7** → reuse of SPEC-0054/0055 tests for the new kinds (continuity,
  determinism, 44.1/48/96 kHz, bounded, errors, allocation, live ≡ phrase).
- **AC8** → bridge host tests for kinds 4–6; CI wasm build; browser smoke
  run with the Sueño preset (no console errors, scope shows the flute's
  even partials).
- **AC9** → renders, gates, A/B.

### Amendments from the first Green run (2026-12-05)

The plucked strings passed every criterion as drafted. The flute did not:
the drafted loop (one inverting reflection, STK's cubic jet table, a 0.32
jet) oscillated at 1.5·f. Each change below was measured with the
acceptance tests and a probe sweeping pitch, dynamics and pressure.

1. **No net inversion in the bore loop.** Both ends of an open tube
   invert, so the round trip does not; with one inversion the loop is a
   closed tube (modes at `f/2, 3f/2, …`) and it sounded `3f/2`. STK gets
   around this with a bore 1.5 periods long, sounding its third mode.
2. **Jet transit of half a period.** The jet path and the bore agree on
   the fundamental when the jet delay is `P/2` (the fundamental reaches
   the edge inverted, the end reflection adds to it). Measured: in tune at
   every dynamic, where a pressure-dependent transit drifted ±50 cents.
3. **Embouchure limit, then overblowing.** Up to `p = 0.8` the player
   keeps the transit at `P/2` (flutists shorten the lip-to-edge distance
   as they blow harder; Fletcher, JASA 57, 1975); above it the transit
   falls as `0.8/p`, so at `p = 1.6` it is `P/4` and both paths agree on
   the octave. AC3 measured: 585.3 Hz for 587.4 (−6 cents).
4. **Jet table `tanh(3.3·x + 0.9)`, not `x(x² − 1)`.** The clamped cubic
   saturated to a square wave (odd partials, `A₃ > A₁`). The offset
   `tanh` (Verge & Fletcher's jet–edge model) is asymmetric, so even
   partials appear; its mean flow is the step that starts a note (with
   `noise = 0` the drafted model never spoke). Offsets above ≈ 1 stop
   the oscillation.
5. **Bore loss: a one-pole whose cut-off follows the pitch (2·f),
   normalised to unity at the fundamental, not the linear-phase FIR.** At
   `P/2` the jet drives every odd mode equally; the linear-phase FIR is too
   gentle at low frequencies to favour the fundamental and the flute
   jumped to `3f`. The one-pole's phase delay is compensated exactly, as
   is the DC blocker's. Measured: within ±1.8 cents across C4–C7 at
   dynamics 0.6 after a loop-length correction of +2.5 cents (the
   self-sustained oscillation runs that sharp of the linear tuning).
6. **Output: the flow after the bore's loss, differentiated.** Taking the
   jet's raw split put the centroid near 3 kHz for A4 and the wave in
   spikes; after the loss it is ≈ 1.5 kHz, harmonics falling about
   6 dB per partial. Level is normalised by `1000/f` (the difference
   radiates ∝ f).
7. **Pressure defaults 0.65–0.8; breath noise `∝ p⁴`.** The note speaks
   from `p ≈ 0.55`. Broadband breath noise dominates a spectral centroid,
   so with noise proportional to the flow a soft note measured brighter
   than a loud one; noise now rises as `flow·(p/0.8)³` (aeroacoustic
   noise grows much faster than flow; Curle 1955), measured centroid
   1492 → 1799 Hz from `d = 0.2` to `1.0` (+21 %).
8. **AC2's floor is measured relative to each instrument's own
   fundamental**, so loudness does not count: flute −79.5 dB, clarinet
   −100.4 dB re A₁. `A₂ − A₁` measured −14.6 dB (limit −15: the margin is
   thin; the clarinet's gap is 40–60 dB).
9. **Plucks take the note's dynamics unsmoothed.** The performer's 10 ms
   dynamics smoother starts at 0, so the first pluck of every phrase was
   at dynamics ≈ 0. `Controls` gains `started`, `bend`, `held`,
   `target_hz` and `target_dynamics` for the plucked string.

## 7. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-04 | Jet drive after STK `Flute`; extended Karplus–Strong for plucks | Standard, well-documented, cheap enough for live use. |
| 2026-12-04 | Linear-phase loss in both loops | SPEC-0054 measured how a dispersive loss detunes a waveguide. |
| 2026-12-04 | Re-pluck adds to the ringing string | That is what a real re-pluck does; it also avoids a click. |
| 2026-12-05 | Flute amended (§ Amendments 1–8) | Measured in the first Green run. |
| 2026-12-05 | Bridge error code −19 `GLIDE_NOT_SUPPORTED`; worklet 16 voices | Harp bends are refused with their own code; harp (4) and guitar (3) voices fit with the R-0055 eight. |

## Changelog

- 2026-12-04 — created as Draft.
- 2026-12-04 — Accepted with R-0056.
- 2026-12-05 — Amendments from the first Green run (flute design, AC2 floor reference, pluck dynamics).
