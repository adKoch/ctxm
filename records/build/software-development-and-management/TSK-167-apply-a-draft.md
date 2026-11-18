---
id: TSK-167
title: "Core: apply a draft and keep the project's own layer"
status: proposed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-167-draft-apply
depends_on: [TSK-160]
scope: [to be set when written]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Goal
Applying a draft writes exactly what its preview showed, records the own layer as managed (kept in `.ctxm/`, applied
on top at every later plan, `unchanged` in status), and removes the draft (REQ-009 §2.6, §2a.8; ADR-022 §2, §4).

## Log
- 2026-11-18: goal written by the Leader; the item is written in full when TSK-160 is merged.
