# R-0071 — The cockpit: one modern control deck for every scene, with saved configurations

- **Status:** Draft
- **Milestone:** M10 — Refuge scenes
- **Owner:** Gustavo Delgadillo
- **Created:** 2026-12-17
- **Depends on:** R-0061 (shared scene engine), R-0066 (focus scene)
- **Realized by:** SPEC-0071 (Draft)
- **Verified by:** the browser checks in SPEC-0071 §6 and the owner's verdict

## 1. Statement

The controls under every scene become a **cockpit deck**, like the console of a
ship: the scene is the viewport, and below it sit a few grouped modules —
**Mezcla** (master knob, faders, noise), **Música** (mode, style, energy,
kick), **Tiempo** (the block disc) and a tabbed bay (instruments, Fourier,
recording, outside). Controls are lit buttons, segmented bars and faders, not
a long page of form fields.

A **«Mis configs»** bar saves everything the owner has set under a name, and
loads or deletes it later, so a combination they like is one click away.

## 2. Rationale

The owner found the current panel hard to read («no veo dicho control», a
selector hidden under a mode they had not chosen) and asked for «una cabina
de mando de una nave» that is more intuitive and modern, and for named
saved configurations. Grouping by task, showing only what applies, and
making the state visible at a glance are the goal.

## 3. Acceptance criteria

1. The five scenes share one deck; a scene only declares its modules.
2. Every control that exists today exists in the cockpit (no loss).
3. Options that depend on a mode (style, energy, kick) are visible only in
   that mode, in the module where the mode is chosen.
4. «Mis configs» saves, loads and deletes by name; configs survive a reload;
   a corrupt or foreign saved value is ignored, never applied.
5. Keyboard and screen-reader use work (every control is reachable, named and
   shows its state); reduced motion is respected.
6. The deck works from `file://` and at phone width.
7. The scene engine's audio and drawing are unchanged.

8. **Melody presets.** Besides the granular controls, a «Melodía» choice offers
   a few ready-made calm melodies (archetypes in `docs/research-calm-music.md`);
   choosing one is enough, no other setting is needed.
9. **Granular instruments, optional.** A closed «Avanzado» drawer lets the owner
   pick the instrument per role; it is saved in «Mis configs» like any control.
10. **Safe by default.** Attacks ≥ 50 ms, a fade-in of ≥ 10 s, no lyrics or
    sudden accents, noise off, a volume ceiling, and an optional sleep timer;
    the scene says plainly that it is not therapy.

## 4. Out of scope

The Akademos app (another repository); new scenes; changes to the sound.

## 5. Open questions

Which controls belong in the always-visible modules and which in the bay; one
shared config list across scenes, or one per scene (default: per scene, since
their controls differ).
