# shared-fragment-landings
Proposed by: problem-solver, task `REQ-010-3H-template-release` (fix round 1, 2026-11-27).

Proposed: one `landings` for a template's fragment entries in the core, shared by `library/author/landing.rs` and `release_plan/marks.rs`, because both compute a folder fragment's targets the same way over different store types.
