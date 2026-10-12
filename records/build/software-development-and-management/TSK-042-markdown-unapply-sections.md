---
id: TSK-042
title: Markdown unapply takes the template's sections out, keeping the user's edits around them
status: proposed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-042-markdown-unapply-sections
depends_on: [TSK-040]
scope: [crates/core/src/markdown/**, crates/core/src/unapply/**, tests/vectors/markdown/**, wiki/pages/core/formats/markdown/**, wiki/pages/core/history/plans/unapply-plan.md]
wiki:
  - wiki/pages/core/history/update-and-unapply.md   # the unapply rule and the Markdown restore note
  - wiki/pages/core/formats/markdown/merge-and-replace.md   # how template sections are added or merged
  - wiki/pages/core/formats/conflict-markers.md   # the shape of a conflict the restore may write
  - wiki/pages/core/formats/handler-pitfalls.md   # CRLF, BOM, overlapping edits
  - wiki/pages/testing/golden-vectors.md   # vectors for the Markdown restore
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-034 reviewer]
approved_by: adam koc (ADR-016 decision 1, 2026-10-12)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/core/history/plans/unapply-plan.md   # closest model: the restore merge and why Markdown falls back to lines
- wiki/pages/core/formats/markdown/update.md   # the per-section 3-way merge to reuse
- wiki/pages/core/formats/markdown/README.md   # sections, headings, spacing

`[reviewer, tester]`
- wiki/pages/testing/probes/update-probes.md   # every branch keeps the user's original; held files

## Goal
(Outline; written in full when TSK-040 is merged.) An unapply of a Markdown file removes the sections the template
added or merged, section by section, and keeps the user's edits, also next to the template's part (ADR-016).

## Log
- 2026-10-12: created by the Leader from ADR-016 decision 1 (outline). Milestone 3, wave 8.
