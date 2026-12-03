## What

<!-- One paragraph: what this adds, modifies, or removes. -->

## Why

<!-- Requirement (R-NNNN / SPEC-NNNN) and milestone. For every non-obvious decision: what was picked, what was considered, why this won, what cost was accepted. -->

## How

<!-- 2–5 bullets: crates touched, the math used, trade-offs. -->

## Invariants affected

<!-- INV-N from docs/invariants.md. New unsafe or new invariant → documented here. -->

## Real-time & input safety

<!--
- Anything new on the audio callback? What proves no alloc/lock/block?
- New external input (WAV, session JSON, model files, user text)? How is malformed input rejected?
- Can a parameter produce NaN/Inf, aliasing, a click, or > full scale? What bounds it?
If none: "None — pure logic / documentation."
-->

## Tests

- Unit / property:
- Golden signal / spectral:
- Adversarial input:

## Local verification

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

<!-- Plus the render command and what to listen for, when it makes sound. -->

## Out of scope

## Rollback
