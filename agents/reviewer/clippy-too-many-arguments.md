# clippy too-many-arguments counts the receiver

Found in TSK-001 review (2026-10-11). Clippy's `too-many-arguments-threshold` counts `self` as an argument:
with threshold 3, `fn f(&self, a, b, c)` fails with "too many arguments (4/3)" (verified with a probe crate).
Clean-code rule 4 allows 3 arguments plus the receiver, so no single threshold matches the rule exactly:
3 rejects compliant methods, 4 lets free functions with 4 arguments through (the reviewer must check those).
Candidate home: wiki/pages/development/rust-workspace.md (Code style).
