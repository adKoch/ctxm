# Proposal: a script for upgrading one locked Rust dependency
From: problem-solver, task REQ-012-1H-advisory-upgrades (2026-11-21).

Proposed: a `scripts/` entry point for upgrading one locked Rust dependency (update to a precise version, fetch, regenerate notices). Clean-code rule 20 says to work through scripts, and today the step is ad-hoc cargo commands.

Docs (same report): the steps are missing (`cargo update -p <crate> --precise <v>`, then `cargo fetch --locked` before `scripts/notices.sh`, which runs cargo metadata `--frozen`); docs/web-ui.md covers only npm.
