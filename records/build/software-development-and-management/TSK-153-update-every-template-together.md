---
id: TSK-153
title: "Core: update plans every template of a project together"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-153-update-together
depends_on: [TSK-151, TSK-152]
scope: [crates/core/src/update/**, crates/core/src/apply/plan.rs, crates/core/src/apply/identity.rs, crates/core/src/unapply/identity.rs, wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/history/plans/apply-identifier.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/core/history/plans/update-whole.md, wiki/pages/core/history/plans/README.md]
wiki:
  - wiki/pages/core/history/update-and-unapply.md   # the three-way merge semantics the whole update keeps
  - wiki/pages/core/history/plans/dropped-files.md   # a file that leaves the whole is planned as 0.6 plans it
  - wiki/pages/core/history/plans/apply-plan.md   # the plan shape and write plan that update shares with apply
  - wiki/pages/core/history/ctxm-folder/lock.md   # the lock (format 5 after TSK-152): templates list, per-file template
  - wiki/pages/testing/probes/history/update-probes.md   # reviewer and tester: update cases already probed
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/plans/update-plan.md   # closest model: plan_update as built; this task changes it
- wiki/pages/core/library/flattening.md   # flattening an ordered list of templates as one whole (TSK-151)
- wiki/pages/core/history/plans/apply-identifier.md   # plan identifiers and their version tag

## Goal
Core plans an update of a project with several templates as one whole: every template's current version, flattened in
the project's order, onto each file's stored original, merged three ways with the file on disk, so a file several
templates write keeps every template's parts and the owner's edits (REQ-009 §2.1, §2a.4; ADR-022 §1–2).

## Acceptance criteria
```gherkin
Scenario: a shared file keeps both templates' parts
  Given a project whose history lists templates A and B, both adding a section to CLAUDE.md, and B has a newer version
  When an update is planned
  Then CLAUDE.md's planned content has A's section and B's new section, and the owner's own edit is kept

Scenario: a project with one template updates as in 0.6
  Given a project with one template
  When an update is planned
  Then the plan and its files equal what 0.6 planned for the same library and project (the identifier differs only
    by its new version tag)

Scenario: files that leave or join the whole
  Given A's new version drops a file that only A wrote, and adds a file that B also writes
  When an update is planned
  Then the dropped file is planned as 0.6 plans a dropped file, and the shared file lists both templates

Scenario: a conflict names the file
  Given the owner edited the same lines that B's new version changes
  When an update is planned
  Then the file is planned as conflicted, as in 0.6

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- The whole's flattened name (`Flattened::template`, the names joined) is never stored or shown as a template's name;
  names come from the project's list (TSK-151 review).
- Plan identifiers get a new version tag (ADR-022 consequences); a 0.6 identifier is not accepted.
- No CLI or server change: their single-template refusals stay until TSK-156.
- Every template of the project moves to the given library commit (updating only one template waits on the owner's
  answer; see Log).

## Out of scope
- Adding a template to a project (TSK-154); unapplying one (TSK-155); the project's own layer (TSK-158).

## Testing notes
- Core unit tests with an in-memory library and project: two templates sharing CLAUDE.md, a dropped and a joined
  file, a conflict, and the one-template case compared with 0.6's results.

## Release notes
- (with TSK-156) `ctxm update` brings every template of a project up to date together.

## Log
- 2026-11-18: written by the Leader. Open with the owner: REQ-009 §2a.4 "`ctxm update <template>` only that one"
  conflicts with one library commit per project (a shared layer such as `coding` cannot be at two versions).
- 2026-11-18: references set by the librarian (c748011c); dispatch after TSK-152 merges. Librarian flag: lock.md says version 4 until TSK-152 merges.
- 2026-11-18: dispatched to worker (wave 2, parallel with the other wave-2 task).
- 2026-11-18: Leader fixed a contradiction in the one-template scenario (identifier vs new version tag) before dispatch.
- 2026-11-18: submission 60fcfc4f. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/plans/update-plan.md — a managed file's new render is combined onto its stored base, so an unchanged whole reproduces `rendered` byte for byte
  Wiki: must-read wiki/pages/core/library/flattening.md — `flatten_list` flattens an ordered list as one whole; `Flattened::template` is only the joined names and `source` can be a linked template
  Wiki: must-read wiki/pages/core/history/plans/apply-identifier.md — update ids use the shared `Fingerprint` under their own version tag
  Wiki: read wiki/pages/core/history/ctxm-folder/lock.md, wiki/pages/core/history/plans/dropped-files.md, wiki/pages/core/history/update-and-unapply.md, wiki/guidelines.md (word limit and how to split)
  Wiki: created wiki/pages/core/history/plans/update-whole.md
  Wiki: updated wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/history/plans/apply-identifier.md (how to show a tag bump changed nothing else), wiki/pages/core/history/plans/README.md, wiki/pages/core/history/update-and-unapply.md
  Wiki: saved ~10 min (update-plan.md)
  Proposed: records/build/software-development-and-management/proposed/lock-templates-lose-added-order.md
- 2026-11-18: review round 1: CHANGES REQUESTED (blocking: directory fragments' files get no writers, so update fails with NoTemplate). Leader decision on the reviewer's question: the wiki-only additions (plans/update-whole.md, plans/README.md) join `scope:`. Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/core/history/plans/update-plan.md — a managed file's new render is combined onto its stored base, so an unchanged whole reproduces `rendered`; I used it to check that `combined_onto` now reads every history file.
  Wiki: must-read wiki/pages/core/library/flattening.md — `flatten_list` flattens an ordered list as one whole and `Flattened::template` is only the joined names; I checked that the joined name never reaches the history.
  Wiki: must-read wiki/pages/core/history/plans/apply-identifier.md — update ids use the shared Fingerprint under their own version tag; bumping the tag to 2 refuses 0.6 ids.
  Wiki: read wiki/pages/core/history/ctxm-folder/lock.md, wiki/pages/core/history/plans/apply-plan.md, wiki/pages/core/history/plans/update-whole.md
  Wiki: also used crates/core/src/apply/fragments.rs (directory expansion), to confirm finding 1
  Wiki: saved ~10 min (apply-plan.md — directory fragment expansion pointed straight at the gap)
- 2026-11-18: round-2 submission ff5ca848 (on 95160cf4, main merged in). Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/core/history/plans/update-plan.md — a managed file's new render goes onto its stored base, so a whole with no change reproduces `rendered`
  Wiki: must-read wiki/pages/core/library/flattening.md — flatten returns entries, and a directory entry's target is the folder until the fragments are read
  Wiki: must-read wiki/pages/core/history/plans/apply-identifier.md — update ids use `Fingerprint` with their own tag (`ctxm update plan 2`)
  Wiki: read wiki/pages/core/history/plans/apply-plan.md (a directory fragment becomes one fragment per file)
  Wiki: updated wiki/pages/core/history/plans/update-whole.md
  Wiki: cost ~3 min (where directory fragments are expanded into files: apply/fragments.rs, not flatten)
- 2026-11-18: review round 2 PASS. Merged 080378e2; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/plans/update-plan.md — a managed file's new render is combined onto its stored base; checked that the directory file's update is a plain `Modify` with the new content.
  Wiki: must-read wiki/pages/core/library/flattening.md — flatten returns entries, and a directory entry's target is the folder until the fragments are read; this is the gap the fix closes.
  Wiki: must-read wiki/pages/core/history/plans/apply-identifier.md — update ids keep the tag `ctxm update plan 2`, unchanged in this round.
  Wiki: read wiki/pages/core/history/plans/update-whole.md, wiki/pages/core/history/plans/apply-plan.md
  Wiki: saved ~5 min (apply-plan.md — where directory fragments are expanded into files)
