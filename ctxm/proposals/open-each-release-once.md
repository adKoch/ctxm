# open-each-release-once
Proposed by: problem-solver, task `REQ-010-3D-follow-versions` (fix round 1, 2026-11-27).

Proposed: let `copy_all` and `apply/fragments.rs` `read` open each distinct `ReadFrom` once per call rather than once
per entry (inspection nit 3's remainder), because a release's commit is still opened again for every entry it brings;
cost not measured.
