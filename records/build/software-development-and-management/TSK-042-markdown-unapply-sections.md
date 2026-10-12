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
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-034 reviewer]
approved_by: adam koc (ADR-016 decision 1, 2026-10-12)
---
## Must read

## Goal
(Outline; written in full when TSK-040 is merged.) An unapply of a Markdown file removes the sections the template
added or merged, section by section, and keeps the user's edits, also next to the template's part (ADR-016).

## Log
- 2026-10-12: created by the Leader from ADR-016 decision 1 (outline). Milestone 3, wave 8.
