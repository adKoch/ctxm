# e2e-layout-paths-in-tests
Proposed by: problem-solver, task `REQ-010-4M-e2e-helpers` (fix round 1).

"Proposed: use `library_repo::manifest_path` and `fragment_path` instead of the literal `local/templates/...` and `local/fragments/...` paths in `tests/e2e/tests/` (`copy_contents.rs`, `git_adapter*.rs`, `join_*.rs`, `library_*.rs`, `m2_scenarios_03.rs` and others). Today the library layout is still spelled in about 25 test files, and those are outside 4M's scope."

Also (inspector, 4M round 2, nit): "`tests/e2e/src/apply_sandbox.rs:48` (nit). The new doc comment on `executable_fragment`, "Writes `local/fragments/<path>`, executable.", spells the library layout again, right after the fix gave that layout one owner in `fragment_path`. The two older doc lines at 38 and 43 do the same. If the layout changes, these comments go stale without any check noticing. Saying "Writes the library's fragment `path` (`fragment_path`)" would keep the layout in one place."
