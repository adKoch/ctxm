# release-marks-r3-nits
Proposed by: inspector, task `REQ-010-3H-template-release` (inspection r3, 2026-11-27; placed by main).

- `tests/release_plan_marks.rs:31-42`: the union test does not pin "both" (the first landing carries no mark); make `kit/env` executable so every landing is pinned.
- `releasing/extending.md:2`: `covers:` lacks `tests/release_plan_marks.rs`.
- `porcelain/mode.rs:24`: a doc comment at 103 columns.
