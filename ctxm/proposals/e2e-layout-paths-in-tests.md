# e2e-layout-paths-in-tests
Proposed by: problem-solver, task `REQ-010-4M-e2e-helpers` (fix round 1).

"Proposed: use `library_repo::manifest_path` and `fragment_path` instead of the literal `local/templates/...` and `local/fragments/...` paths in `tests/e2e/tests/` (`copy_contents.rs`, `git_adapter*.rs`, `join_*.rs`, `library_*.rs`, `m2_scenarios_03.rs` and others). Today the library layout is still spelled in about 25 test files, and those are outside 4M's scope."
