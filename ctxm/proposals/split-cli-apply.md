# Split crates/cli/src/commands/apply.rs under 200 lines
Proposed by: problem-solver, task REQ-010-3K-releases-reach-readers fix round 1 (2026-11-27)

Proposed: split `crates/cli/src/commands/apply.rs` (moving `Planner` into `apply/planner.rs`, like `update/planner.rs`), to bring it under 200 lines without the reason line.
