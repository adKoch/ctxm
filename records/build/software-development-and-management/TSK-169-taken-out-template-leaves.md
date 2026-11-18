---
id: TSK-169
title: "A template taken out always leaves the project; taking everything out leaves only plain files"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-169-template-leaves
depends_on: [TSK-167]
scope: [crates/core/src/unapply/**, crates/core/src/update/whole/recording.rs, crates/core/src/history/own/**, crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/**, tests/e2e/tests/cli_several_templates_update*.rs, tests/e2e/tests/cli_unapply_own*.rs, docs/cli.md, wiki/pages/cli/unapply-command/**, wiki/pages/core/history/plans/unapply-plan/**, wiki/pages/core/history/ctxm-folder/own-layer.md, wiki/pages/core/history/plans/unapply-restore.md, wiki/pages/core/history/ctxm-folder/draft-apply.md]
wiki:
  - wiki/pages/core/history/ctxm-folder/draft-apply.md   # the plan that records templates (`Recording::finish`), the own layer's "Limits" line TSK-169 settles; 384 words
  - wiki/pages/core/history/plans/update-whole.md   # `plan_whole` and its recording, which a released file leaves; 581 words: split before adding
  - wiki/pages/core/history/ctxm-folder/lock.md   # a template leaving the lock, `.` in templates, managed vs not managed; 584 words: do not add
  - wiki/pages/cli/unapply-command/README.md   # the CLI flow, registry step and tests (475 words)
  - wiki/pages/cli/unapply-command/review.md   # the held-file notes and finishing hint the review changes for a released file
  - wiki/pages/core/history/plans/unapply-plan/README.md   # the 0.6 plan whose held-file behaviour a single template must keep
  - wiki/pages/testing/probes/history/unapply-probes.md   # probes of unapply in a real project, for the reviewer
rounds: { review: 2/3, defect: 0/3 }
found_by: TSK-155 reviewer; TSK-167 worker
approved_by: adam koc (chat, 2026-11-18 — REQ-009 amendment 1, "a")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/plans/unapply-plan/several.md   # closest model (TSK-155/168): one of several, every template, `finish_taken_out`, the held files this task releases

[worker, reviewer]
- wiki/pages/core/history/plans/unapply-restore.md   # per-file results (edited, deleted, held) and "One template of several"; 558 words
- wiki/pages/core/history/ctxm-folder/own-layer.md   # `own.toml` and `own/` that "everything out" must remove; new page split from draft-apply.md

[worker, reviewer, tester]
- wiki/pages/cli/unapply-command/taking-out.md   # `--template` flow, review words ("held file keeps...") to change; the e2e test's page

## Goal
When one template is taken out of several, it always leaves the project: a file only it wrote that the owner edited
or deleted stays as the owner left it and is no longer managed, and the template's parts never come back on a later
update (REQ-009 §6.2). When every template is taken out, the project's own parts stay in the files as plain text and
nothing of ctxm is left, the own layer included (REQ-009 §2a.8, Leader's reading in the Log).

## Acceptance criteria
```gherkin
Scenario: a template whose file the owner edited still leaves
  Given a project with templates [A, B], where the owner edited a rule file only B wrote
  When the owner runs ctxm unapply --template B
  Then the rule file stays as the owner edited it, is no longer managed, the lock lists only A, and the review
    says the file is left as it is and no longer managed

Scenario: it does not come back
  Given that project after B was taken out, and a newer A in the library
  When the project is updated
  Then nothing of B is planned or written

Scenario: a deleted file stays deleted
  Given a project with [A, B], where the owner deleted a file only B wrote
  When B is taken out
  Then the file stays deleted and B leaves the lock

Scenario: everything out leaves plain files
  Given a project applied from a draft with [A] and an own fragment in CLAUDE.md
  When the owner runs ctxm unapply and confirms
  Then CLAUDE.md keeps the own part as plain text, .ctxm/ is gone, and nothing of ctxm is left

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- A project with one template, unapplied, keeps 0.6's behaviour for a held file (its plan and review unchanged).
- Nothing the owner wrote is lost: a released file is never overwritten or removed.

## Out of scope
- Drafts' commands (TSK-161, TSK-170).

## Testing notes
- Core tests for the released file (edited, deleted), the later update, and everything out with an own layer; one
  CLI e2e test of `--template` with an edited B-only file.

## Release notes
- Taking a template out of several always removes it; your edited files stay as you left them.

## Log
- 2026-11-18: goal written by the Leader from the owner's answer; written in full after TSK-167 (both touch core
  unapply).
- 2026-11-18: also carries proposed/own-layer-on-unapply.md (from TSK-167): unapplying every template must leave only
  the own parts (REQ-009 §2a.8); both touch core unapply.
- 2026-11-18: Leader reading of REQ-009 §2a.8 (from TSK-167's review): unapplying every template leaves the own parts
  in the files as plain text, removes `.ctxm/own.toml` and `.ctxm/own/`, and ctxm leaves the project; a project with
  only the own layer never exists.
- 2026-11-18: references set by the librarian (d5b60060); scope fixed (unapply-plan/**, ctxm-folder/own-layer.md). Dispatched to worker (wave 9, parallel with TSK-161).
- 2026-11-18: submission b9928e8d. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan/several.md — `finish_taken_out` keeps a template listed while a held file names it; releasing held files in taken-out makes it drop B
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — the held rows (`Keep(Conflict)`, `Keep(Deleted)`) are the ones `release` turns into `Release::Keep`
  Wiki: must-read wiki/pages/core/history/ctxm-folder/own-layer.md — `compose_own_layer(files, own)` removes contents no longer listed and own.toml when empty; used for "everything out"
  Wiki: must-read wiki/pages/cli/unapply-command/taking-out.md — the review's `Keep` note and the held-file summary that this task simplifies
  Wiki: read wiki/pages/core/history/ctxm-folder/draft-apply.md, wiki/pages/cli/unapply-command/README.md, wiki/pages/cli/unapply-command/review.md, wiki/pages/core/history/plans/unapply-plan/README.md
  Wiki: updated wiki/pages/core/history/plans/unapply-plan/several.md (release, the no-template-left section, tests), wiki/pages/core/history/plans/unapply-restore.md, wiki/pages/core/history/ctxm-folder/own-layer.md (new section "When no template is left"), wiki/pages/core/history/ctxm-folder/draft-apply.md (Limits line rewritten, the draft still holds), wiki/pages/cli/unapply-command/taking-out.md, wiki/pages/cli/unapply-command/review.md, wiki/pages/cli/unapply-command/README.md, wiki/pages/core/history/plans/unapply-plan/README.md
  Wiki: missing nothing found to say how to render an own fragment outside `plan_whole` (no library, no template variables); now noted in own-layer.md
  Wiki: saved ~10 min (unapply-plan/several.md) | cost ~10 min (how the own layer is rendered and combined: read update/whole.rs, apply/targets.rs, library/own.rs)
  Proposed: records/build/software-development-and-management/proposed/draft-left-out-template-held.md
  Proposed: records/build/software-development-and-management/proposed/own-part-render-without-template-defaults.md
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: `unapply <file>` / `--take-original` of a held own-marked file restores onto the bare base and leaves own.toml behind). Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan/several.md — `finish_taken_out` kept a template listed while a held file named it; checked that `release` leaves no held file on the `--template` path, so B leaves the lock
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — the held rows (`Keep(Conflict)`, `Keep(Deleted)`) keep the base as the only copy of the original; used to check what `release` drops, and that it matches §6.2
  Wiki: must-read wiki/pages/core/history/ctxm-folder/own-layer.md — `compose_own_layer` removes `own.toml` only when given an empty list; this led to finding 1 (the `File` path never calls it)
  Wiki: must-read wiki/pages/cli/unapply-command/taking-out.md — the review's `Keep` note and held-file summary; checked the new single wording and the registry step
  Wiki: read wiki/pages/cli/unapply-command/review.md, wiki/pages/core/history/ctxm-folder/draft-apply.md, wiki/pages/core/history/plans/unapply-plan/README.md
  Wiki: missing what `unapply <file>` / `--take-original` do with an own-marked file (no page says it)
  Wiki: saved ~10 min (unapply-restore.md) | cost ~5 min (where `.ctxm/` empty folders are pruned: project-fs/src/folders.rs)
- 2026-11-18: round-2 submission 2b63d290. Sent to reviewer (round 2).
  Wiki: updated wiki/pages/core/history/plans/unapply-plan/several.md
  Wiki: updated wiki/pages/core/history/ctxm-folder/own-layer.md
  Wiki: saved ~5 min (reviewer note agents/reviewer/own-layer-held-file-later-unapply.md gave the reproduction) | cost ~0 min
- 2026-11-18: review round 2 PASS (non-blocking: docs/cli.md does not say a last-file unapply with an own layer also lists the own files; one long wiki line). Merged 8672563f; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan/several.md — `finish_taken_out` and the "no template left" section; checked that the new `File`/`TakeOriginal` row matches `leaves_no_template`
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — held rows keep the base as the only copy of the original; checked that `original::take` still gives the named file exactly its original
  Wiki: must-read wiki/pages/core/history/ctxm-folder/own-layer.md — `compose_own_layer` removes `own.toml` only when given an empty list; now reached from the later `File`/`TakeOriginal` unapply
  Wiki: must-read wiki/pages/cli/unapply-command/taking-out.md — the 0.6 finishing hint (`unapply <file>`, `--take-original`) is the path the fix now covers
  Wiki: also used agents/reviewer/own-layer-held-file-later-unapply.md (my round-1 note)
  Wiki: saved ~5 min (own-layer-held-file-later-unapply.md) | cost ~0 min
