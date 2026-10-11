---
covers: [Cargo.toml, crates/**, .claude/rules/clean-code.md]
reviewed: 2026-10-11
---
# Rust workspace conventions

Only what the records decided; further conventions come from tasks.

## Structure
- A Cargo workspace with `core`, `cli` and `server` crates; see `../architecture/workspace.md`.
- **Rule (ADR-002):** `core` knows no adapters.
- **Rule (ADR-002):** a new crate dependency is confirmed by the task that adds it.

## Code style
Clean code rules apply to product and test code alike: `.claude/rules/clean-code.md`. Read it before writing; this
page does not copy it. Format with `scripts/format.sh`; lint (clippy with warnings as errors) with
`scripts/lint.sh`.

## Branches and tasks
- **Rule (ADR-001):** work happens on `task/TSK-nnn-<slug>`; releases have no branches until there is a usable one.
- **Rule (ADR-001):** every merge and format handler change comes with golden vectors; see `golden-vectors.md`.

## Reproducibility
- **Rule (REQ-001, P6):** every step works through `nix develop` plus a script or doc. Setup: `docs/setup.md`.

See `scripts.md`, `../testing/README.md`.
