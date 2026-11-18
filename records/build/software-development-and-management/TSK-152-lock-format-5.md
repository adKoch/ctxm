---
id: TSK-152
title: "Core: lock format 5, a managed file can belong to several templates"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-152-lock-format-5
depends_on: []
scope: [crates/core/src/history/**, crates/core/src/apply/plan.rs, crates/core/src/update/**, crates/core/src/unapply/**, crates/core/src/status/**, crates/cli/src/commands/status.rs, crates/cli/src/porcelain/projects.rs, crates/server/src/api/status.rs, crates/server/src/api/projects.rs, crates/cli/src/commands/apply/review.rs, crates/cli/src/commands/apply/review/tests.rs, crates/cli/src/commands/unapply/review/summary.rs, crates/cli/src/porcelain.rs, crates/core/src/resolve/tests.rs, tests/e2e/src/managed_project.rs, wiki/pages/core/history/ctxm-folder/lock.md, wiki/pages/core/history/README.md]
wiki:
  - wiki/pages/core/history/update-and-unapply.md   # callers of the record that change mechanically
  - wiki/pages/core/history/status-and-diff.md   # status reads the per-file template
  - wiki/pages/testing/probes/history/history-lock-probes.md   # earlier lock probes: round trips, refusals
  - wiki/pages/core/history/plans/apply-plan.md   # where the apply plan records a file's template
  - wiki/pages/development/rust-workspace.md   # crate layout and test conventions
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/ctxm-folder/lock.md   # the lock as built (version 4): fields, older versions read, checks on read
- wiki/pages/core/history/README.md   # the history model and the pages around it

## Goal
The project's history can record that a managed file belongs to several templates, in a new lock format that still
reads every older lock, so later tasks can plan a project with several templates (ADR-022 §3, REQ-009 §3).

## Acceptance criteria
```gherkin
Scenario: a format-4 lock reads as before
  Given a project applied by ctxm 0.6 (lock format 4)
  When ctxm reads its history
  Then every file belongs to the one applied template, and status, diff, update and unapply behave as in 0.6

Scenario: the next write uses format 5
  Given a project with a format-4 lock
  When ctxm writes its history (an update or a resolve)
  Then the lock is format 5 and lists, for each file, the templates it belongs to

Scenario: a file of several templates survives a round trip
  Given a history where CLAUDE.md belongs to templates A and B
  When it is saved and read back
  Then CLAUDE.md belongs to A and B, in that order

Scenario: a broken lock is refused clearly
  Given a format-5 lock naming a file's template that the project does not have, or no template for a file
  When ctxm reads it
  Then it is refused with an error naming the file and the template

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Behaviour is unchanged for users: one template per project is still enforced (TSK-153 lifts it).
- Changes outside `history/` are only what callers need to keep working with the new record (mechanical); no new
  behaviour there.
- A lock written by 0.7 need not be readable by 0.6; the format version says so.

## Out of scope
- Several templates in apply, update or unapply (TSK-153–155); drafts (TSK-157).

## Testing notes
- Lock round trips and version reading (format 4 and 5), refusals for inconsistent locks; the existing history and
  CLI tests show nothing else changed.

## Release notes
- The `.ctxm/` lock moves to format 5; older projects are read as they are and upgraded on the next write.

## Log
- 2026-11-18: written by the Leader.
- 2026-11-18: references set by the librarian (24aa9eb). Dispatched to worker (wave 1, parallel with the other wave-1 task).
- 2026-11-18: exception (input-required): six callers outside scope still use the old field (one line each); the branch (dce892ab) does not build without them. Leader decision (within the requirement; scoping slip): the six files join `scope:` — crates/cli/src/commands/apply/review.rs, crates/cli/src/commands/apply/review/tests.rs, crates/cli/src/commands/unapply/review/summary.rs, crates/cli/src/porcelain.rs, crates/core/src/resolve/tests.rs, tests/e2e/src/managed_project.rs. Sent back to the worker.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — older versions are read, and a key in a version older than its own is refused as unreadable. I kept that rule for `templates`.
  Wiki: must-read wiki/pages/core/history/README.md — the history model lives in `crates/core/src/history/`, and the apply, update and unapply plans in their own modules. That is how I found the callers.
  Wiki: updated wiki/pages/core/history/ctxm-folder/lock.md
  Wiki: read wiki/pages/testing/probes/history/history-lock-probes.md (a hostile lock may list 100k files, so the per-file template check uses a set of the applied templates)
  Wiki: saved ~5 min (history-lock-probes.md)
- 2026-11-18: submission 85885e04 (on dce892ab). Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a key in a version older than its own is refused as unreadable. I kept that rule for `templates` (from 5) and added the reverse for `template`.
  Wiki: must-read wiki/pages/core/history/README.md — the history model is in crates/core/src/history/, and the apply, update and unapply plans are in their own modules. That is how I found the callers.
  Wiki: updated wiki/pages/core/history/ctxm-folder/lock.md
  Wiki: read wiki/pages/testing/probes/history/history-lock-probes.md
  Wiki: saved ~5 min (history-lock-probes.md: a hostile lock may list 100k files, so the per-file check uses a set)
- 2026-11-18: review round 1 PASS (non-blocking: the worker's status note can be dropped; branch was cut from 81fd7ff9, merge keeps records; a stale lock recipe in cli-binary-probes/more-probes.md, note in agents/reviewer/lock-format-5-stale-pages.md; `templates = []` in a v1–4 lock not refused as a newer key, same as `folders`). Merged 7db11eaf; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — a key in a version older than its own is refused as unreadable; I checked that `check_added_keys` keeps this for `templates` (from 5) and that `check_replaced_template` adds the reverse for `template`.
  Wiki: must-read wiki/pages/core/history/README.md — the history model lives in crates/core/src/history/ and the apply/update/unapply plans are separate modules; I used this to check that every caller of `ManagedFile.template` was converted.
  Wiki: read wiki/pages/core/history/status-and-diff.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/core/history/plans/apply-plan.md, .claude/rules/clean-code.md
  Wiki: also used wiki/pages/testing/probes/cli-binary-probes/more-probes.md (found a stale lock recipe there)
  Wiki: saved ~5 min (lock.md: version-key rule made the refusal checks quick to verify)
