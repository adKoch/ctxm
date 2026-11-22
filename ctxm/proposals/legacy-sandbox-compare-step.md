# Keep the legacy_sandbox comparison with ctxm 0.7.0 repeatable
Proposed by: problem-solver, task REQ-010-3C-git-tags fix round 1 (2026-11-22)

Proposed: keep the byte-for-byte comparison of `legacy_sandbox` with ctxm 0.7.0 as a repeatable step (a script or a documented probe on a testing page, with 0.7.0 built from its tag by the flake), because `compare-0.7.sh` goes when the task folder is deleted and it calls a host `ctxm` and `git` (inspection finding 14, 3T's nit).
