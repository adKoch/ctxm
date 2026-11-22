# NewRelease only from a TemplateReference
Proposed by: problem-solver, task REQ-010-3B-versions-port fix round 1 (2026-11-22)

Proposed: 3E builds `NewRelease` only from a `TemplateReference` (or `NewRelease` gets a checked constructor), so no unchecked name reaches `store_release`; found in 3B fix round 1.
