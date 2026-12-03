# ADR-002 · Methodology follows Wari's style

**Status**: accepted 2026-12-03 (owner decision, Gustavo Delgadillo).

## Context

The repo was bootstrapped (2026-06-10) from a generic methodology
template: a project-agnostic `CLAUDE.md` "constitution", a separate
`project-specifics.md`, and a three-agent fleet in `.claude/agents/`
(orchestrator, architect, qa). Meanwhile Wari developed a project-
specific `CLAUDE.md` with a co-architect protocol, absolute rules, an
invariant catalog, a fixed PR template, prior art, ADRs and a
STATE-OF-PLAY file — and the owner's global agent setup now assigns
roles (Claude orchestrates, Qwen collates, Antigravity cross-reviews).

## Decision

1. `CLAUDE.md` is rewritten in Wari's structure and becomes
   project-specific; `project-specifics.md` is folded into it and
   removed.
2. New: `docs/invariants.md`, `docs/STATE-OF-PLAY.md`,
   `docs/prior-art.md`, `docs/adr/`, `.github/pull_request_template.md`.
3. **Kept**: `requirements/` + `specs/` and the requirement loop — they
   are the project's paper trail (R-0001…R-0043) and work.
4. **Removed**: `.claude/agents/` and `docs/agents.md`. Review roles come
   from the global agent roles (cross-review: the reviewer is never the
   implementer).

## Consequences

- Historical requirement files say "see project-specifics.md"; that
  content now lives in `CLAUDE.md` (Project Identity, Domain notes).
  They are not rewritten.
- Real-hardware gating, Wari's last test layer, becomes the
  **listening run** here: necessary, not sufficient.

## Alternatives considered

- **Keep the generic template.** Rejected: it does not carry rules
  specific to real-time audio, nor a place for invariants and decisions.
- **Drop requirements/specs for ADR-only like Wari.** Rejected: the
  per-requirement acceptance criteria are what the tests are derived
  from.
