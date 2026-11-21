# Proposal: a script for upgrading one locked Rust dependency
From: problem-solver, task REQ-012-1H-advisory-upgrades (2026-11-21).

Proposed: a `scripts/` entry point for upgrading one locked Rust dependency (update to a precise version, fetch, regenerate notices). Clean-code rule 20 says to work through scripts, and today the step is ad-hoc cargo commands.

Docs (same report): the steps are missing (`cargo update -p <crate> --precise <v>`, then `cargo fetch --locked` before `scripts/notices.sh`, which runs cargo metadata `--frozen`); docs/web-ui.md covers only npm.

Also (inspector, 1H round 1, nit 2): the npm range rose to `^21.0.4`, but the Cargo requirements stayed `libz-sys = "1"` and `pulldown-cmark = "0.13"`, so only `Cargo.lock` keeps the vulnerable crate versions out. A Rust upgrade step could raise the manifest requirement too.
Also proposed by: reviewer, task REQ-012-1H-advisory-upgrades round 1 (2026-11-21).
