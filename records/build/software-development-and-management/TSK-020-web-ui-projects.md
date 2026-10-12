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
  - wiki/pages/core/history/resolve.md   # what blocks a resolve and what it writes: the CLI must then see it resolved
  - wiki/pages/core/history/status-and-diff.md   # file states and diffs the project views show
  - wiki/pages/web-ui/README.md   # the UI page TSK-019 grows
  - wiki/pages/security/README.md   # code-running marks in every diff; no upload of unmanaged files
  - wiki/pages/core/formats/conflict-markers.md   # the markers the merge view shows
  - wiki/pages/core/history/plans/update-plan.md   # incoming changes and conflicts
  - wiki/pages/cli/output-and-exit-codes.md   # escaping of displayed text
  - wiki/pages/server/README.md   # the API the UI calls
  - wiki/pages/testing/e2e.md   # fixtures for a conflicted project (write_conflicted_project)
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002, ADR-008)
---
## Must read (provisional; the librarian revises it when the outline is written in full)

[worker, reviewer, tester]
- wiki/pages/core/history/resolve.md   # closest model: the resolve rules the UI's resolution must meet
- wiki/pages/core/history/status-and-diff.md   # the states and diffs shown

[worker, reviewer]
- wiki/pages/web-ui/README.md   # the UI as TSK-019 built it
- wiki/pages/security/README.md   # code-running changes marked in every diff

## Goal
(Outline; written in full when TSK-018 and TSK-019 are merged.) The web UI shows each registered project's status and
diffs, and resolves a conflict with CodeMirror's merge view so that `ctxm status` then sees it as resolved (REQ-001 §6).

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 3.
