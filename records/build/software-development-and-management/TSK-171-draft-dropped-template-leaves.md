---
id: TSK-171
title: "Correction: a template a draft drops always leaves the project"
status: completed
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-171-draft-drop-leaves
depends_on: [TSK-167, TSK-169]
scope: [crates/core/src/draft/**, crates/core/src/update/files.rs, crates/core/src/update/whole/**, crates/core/src/unapply/given_back.rs, wiki/pages/core/history/ctxm-folder/draft-apply.md, wiki/pages/core/history/plans/unapply-plan/several.md]
wiki:
  - wiki/pages/core/history/plans/unapply-restore.md   # the table of situations: held vs released, what release changes
  - wiki/pages/core/history/ctxm-folder/draft-preview.md   # the preview must show the edited file as kept and no longer managed
  - wiki/pages/core/history/update-and-unapply.md   # a held file keeps its template listed; when a template leaves the lock
  - wiki/pages/core/history/ctxm-folder/own-layer.md   # the own layer is also a writer that can leave the setup (Before::left_out)
  - wiki/pages/core/history/plans/update-whole.md   # plan_whole / Recording steps the draft plan reuses
  - wiki/pages/core/history/plans/dropped-files.md   # files a kept template stopped writing stay dropped as in an update (must not change)
  - wiki/pages/development/working-in-worktrees.md   # worktree and check routine
rounds: { review: 1/3, defect: 0/3 }
found_by: TSK-169 worker
approved_by: adam koc (chat, 2026-11-18 — "It should come off a draft list")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/ctxm-folder/draft-apply.md   # the draft plan and its Left out rule to change (closest model; in scope)
- wiki/pages/core/history/plans/unapply-plan/several.md   # TSK-169: given_back::release and why the template always leaves, the code path to share

## Goal
Applying a draft that drops a template takes that template out the same way `ctxm unapply --template` does since
TSK-169: a file only it wrote that the owner edited or deleted stays as the owner left it and is no longer managed,
and the template leaves the project's list at once, so nothing of it comes back on a later update (REQ-009 §6.2,
extended to drafts by the owner).

## Acceptance criteria
```gherkin
Scenario: a dropped template leaves even with an edited file
  Given a project with [game-code, nix], where the owner edited a file only nix wrote, and a draft that removes nix
  When the draft is applied
  Then the edited file stays as the owner left it and is no longer managed, and the lock lists only game-code

Scenario: it does not come back
  Given that project after the draft was applied, and a newer game-code in the library
  When the project is updated
  Then nothing of nix is planned or written

Scenario: untouched files of the dropped template are given back
  Given the same project where the owner did not edit nix's files
  When the draft is applied
  Then nix's files get their originals back (or are removed if nix created them), as unapply --template gives them

Scenario: the preview says so
  Given the draft that removes nix, with the edited file
  When the draft is previewed
  Then the edited file is shown as kept as it is and no longer managed

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Same rule and same code path as `ctxm unapply --template` (TSK-169's `release`); nothing the owner wrote is
  overwritten or removed.
- No CLI change (TSK-170 shows what the core plans).

## Out of scope
- Anything else about drafts.

## Testing notes
- Core tests on an in-memory library and project: edited and deleted files of a dropped template, a later update,
  untouched files, the preview.

## Release notes
- Dropping a template from a draft removes it from the project, as `ctxm unapply --template` does.

## Log
- 2026-11-18: written by the Leader from the owner's decision; closes proposed/draft-left-out-template-held.md
  (TSK-169 worker). Correction with the owner's approval.
- 2026-11-18: references set by the librarian (690fd95d); unapply-plan/several.md added to scope. Dispatched to worker (parallel with TSK-170).
- 2026-11-19: the session restarted mid-task; uncommitted work found intact in the worktree; worker resumed.
- 2026-11-19: submission cdfeb289. Sent to reviewer (round 1). Note: the new `PreviewFile::managed` is not shown by the CLI yet (follow-up for the draft show/apply review wording).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-apply.md — the draft plan reaches left-out files through `Before::left_out` → `GiveBack` from `Recording::Drafted`, so swapping the GiveBack is the whole behavioural change
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan/several.md — `given_back::release` turns a held file into `Release::Keep` (no longer managed), so the template leaves the lock; that is the path shared
  Wiki: updated wiki/pages/core/history/ctxm-folder/draft-apply.md (only the "Left out" bullet, plus a new "Preview of a kept file" bullet right after it)
  Wiki: updated wiki/pages/core/history/plans/unapply-plan/several.md
  Wiki: also used wiki/pages/core/history/ctxm-folder/draft-preview.md, wiki/pages/core/history/plans/dropped-files.md (via update/released.rs)
  Wiki: saved ~15 min (unapply-plan/several.md) | cost ~5 min (how the preview could express "no longer managed"; UpdateChange::Keep's doc says files with originals stay managed)
  Proposed: records/build/software-development-and-management/proposed/draft-held-file-comment.md
- 2026-11-19: review round 1 PASS (non-blocking: `give_back` is now a thin wrapper of `release`; the CLI does not read `PreviewFile::managed` yet; `remaining.rs` doc and draft-preview.md still describe the old hold). Merged 826c63e5; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-apply.md — a draft reaches left-out files through `Before::left_out` → the `GiveBack` from `Recording::Drafted`; the updated "Left out" bullet now names `given_back::release` and matches the code.
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan/several.md — `given_back::release` turns a held file into `Release::Keep`, so the template leaves the lock; the edited bullet now says a draft shares it.
  Wiki: also used wiki/pages/core/history/plans/dropped-files.md (a file a kept template stopped writing stays held: unchanged by this diff)
  Wiki: saved ~10 min (unapply-plan/several.md)
