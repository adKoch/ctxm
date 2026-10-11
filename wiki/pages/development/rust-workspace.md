---
covers: [Cargo.toml, crates/**, rustfmt.toml, clippy.toml, .claude/rules/clean-code.md]
reviewed: 2026-10-12
---
# Rust workspace conventions

Only what the records decided; further conventions come from tasks.

## Structure
- A Cargo workspace with `core`, `cli` and `server` crates; see `../architecture/workspace.md`. Today the members
  are `crates/core` (package `ctxm-core`) and `crates/cli` (package `ctxm-cli`, binary `ctxm`). The server arrives
  with its tasks.
- Version, edition and license are set once in `[workspace.package]`; shared dependency versions in
  `[workspace.dependencies]`, which crates reference with `.workspace = true`.
- `ctxm --version` prints the workspace version (clap `version` attribute).
- **Rule (ADR-002):** `core` knows no adapters.
- **Rule (ADR-002):** a new crate dependency is confirmed by the task that adds it.

## Code style
Clean code rules apply to product and test code alike: `.claude/rules/clean-code.md`. Read it before writing; this
page does not copy it. Format with `scripts/format.sh` (`rustfmt.toml`); lint (clippy with warnings as errors) with
`scripts/lint.sh`. Clippy counts `self` as an argument, so `clippy.toml` sets the limit to 4: methods with `self`
and 3 arguments pass (rule 4). The lint therefore does not catch a free function with 4 arguments; review does
(threshold 3 would reject compliant methods). Merging parallel tasks that both touch `Cargo.lock`:
`working-in-worktrees.md`.

## Branches and tasks
- **Rule (ADR-001):** work happens on `task/TSK-nnn-<slug>`; releases have no branches until there is a usable one.
- **Rule (ADR-001):** every merge and format handler change comes with golden vectors; see `golden-vectors.md`.

## Reproducibility
- **Rule (REQ-001, P6):** every step works through `nix develop` plus a script or doc. Setup: `docs/setup.md`.

See `scripts.md`, `../testing/README.md`.
