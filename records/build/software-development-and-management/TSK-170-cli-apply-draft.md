---
id: TSK-170
title: "CLI: ctxm apply writes a draft; the own layer shows as the project's own"
status: proposed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-170-cli-apply-draft
depends_on: [TSK-161]
scope: [to be set when written: cli apply, status, porcelain, unapply review wording, docs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Goal
`ctxm apply` with no template name applies the project's draft with the review, `--dry-run` and `--yes` of every
apply, and refuses when the draft's plan changed since it was shown; `ctxm status`, porcelain and reviews show the
own layer as the project's own, not as `.` (REQ-009 §2.6; TSK-167 review findings 3–4).

## Log
- 2026-11-18: goal written by the Leader; written in full after TSK-161 (both change crates/cli/src/cli.rs).
