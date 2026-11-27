# unapply-refusal-r1-nits
Proposed by: inspector, task `REQ-011-T2-unapply-refusals` (inspection r1, 2026-11-27; placed by main).

Nits 1-4 of `ctxm/tmp/REQ-011-T2-unapply-refusals/inspection-r1.md`: a test without a `catches:` line (`rendering/tests/unfilled.rs:18`); `catches:` lines citing "T-2 defect 1/2"; the D1 advice's `ctxm config library` route is a dead end while `CTXM_LIBRARY` is set; the `DefaultLeaves` advice does not give the value that keeps the text as rendered (the inspector proposes giving it). Also: derive the "no library" and "template gone" e2e cases from a run that opens the library; `docs/cli.md:201-203` reads as conditional.
