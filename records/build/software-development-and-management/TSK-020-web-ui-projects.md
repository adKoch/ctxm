---
id: TSK-020
title: "Web UI: project status and diff, conflict resolution with the merge view"
status: proposed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-020-web-ui-projects
depends_on: [TSK-018, TSK-019]
scope: [web/**, docs/**, wiki/pages/web-ui/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002, ADR-008)
---
## Goal
(Outline; written in full when TSK-018 and TSK-019 are merged.) The web UI shows each registered project's status and
diffs, and resolves a conflict with CodeMirror's merge view so that `ctxm status` then sees it as resolved (REQ-001 §6).

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 3.
