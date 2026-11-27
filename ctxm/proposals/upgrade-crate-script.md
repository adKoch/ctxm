# upgrade-crate-script
Proposed by: problem-solver, task `v0.8-url-upgrade` (2026-11-27).

Proposed: `scripts/upgrade-crate.sh <crate> <version>` running `cargo update --precise`, `cargo fetch --locked` and `scripts/notices.sh`, so they stop being commands typed by hand (clean-code rule 20).
