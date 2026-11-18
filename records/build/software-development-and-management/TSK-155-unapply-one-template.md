---
id: TSK-155
title: "Core: unapply one template by re-planning the others"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-155-unapply-one
depends_on: [TSK-154]
scope: [crates/core/src/unapply/**, crates/core/src/update/mod.rs, crates/core/src/update/plan.rs, crates/core/src/update/files.rs, wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/unapply-restore.md, wiki/pages/core/history/update-and-unapply.md]
wiki:
  - wiki/pages/core/history/update-and-unapply.md   # merge semantics of an update and an unapply (3-way, clash)
  - wiki/pages/core/history/ctxm-folder/lock.md   # the lock: order of templates, what leaves it when one is unapplied
  - wiki/pages/core/history/plans/original-flag.md   # restored flag when the rule file gets its original back
  - wiki/pages/core/history/plans/update-plan.md   # how a clash is planned as conflicted, identifier and review flow
  - wiki/pages/testing/probes/history/unapply-probes.md   # reviewer/tester probes of unapply
  - wiki/pages/core/history/created-folders.md   # folders freed when a template's only files are removed
  - wiki/pages/core/library/flattening.md   # the flatten order and own layer the re-plan reads
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/history/plans/update-whole.md   # closest model: the whole project's templates planned together (TSK-153)
- wiki/pages/core/history/plans/unapply-plan.md   # the 0.6 unapply plan this task extends (request, refusals, history after, identifier)
- wiki/pages/core/history/plans/unapply-restore.md   # the restore table of one file: shared files, B-only files, clash

## Goal
Taking one template out of a project with several plans the remaining templates as one whole, like an update: files
only that template wrote get their originals back, files it shares keep the other templates' parts and the owner's
edits, and the lock no longer lists it. Taking out the last template works as in 0.6 (REQ-009 §2.2; ADR-022 §2).

## Acceptance criteria
```gherkin
Scenario: one of two templates is taken out
  Given a project with templates [A, B]: both add a section to CLAUDE.md, only B writes a rule file, and the owner
    edited A's section
  When B is unapplied
  Then the rule file gets its original back (or is removed if B created it), CLAUDE.md keeps A's section with the
    owner's edit and loses B's section, and the project's templates are [A]

Scenario: the last template is taken out
  Given a project with one template
  When it is unapplied
  Then the plan equals 0.6's, and no library is read

Scenario: a template the project does not have
  Given a project with templates [A, B]
  When C is unapplied
  Then it is refused, naming C

Scenario: the owner's edit clashes with what is taken out
  Given the owner edited lines inside B's section of CLAUDE.md
  When B is unapplied
  Then CLAUDE.md is planned as conflicted, as an update plans a clash

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Unapplying one file (`ctxm unapply <file>`) and `--take-original` keep their 0.6 behaviour.
- No CLI or server change (TSK-156); the plan keeps its review and identifier flow, with a new version tag if its
  inputs change.

## Out of scope
- Drafts and the own layer (TSK-160).

## Testing notes
- Core tests on an in-memory library and project: shared file, B-only file created and replaced, last template,
  unknown template, clash.

## Release notes
- (with TSK-156) `ctxm unapply <template>` takes one template out and keeps the others.

## Log
- 2026-11-18: written by the Leader.
- 2026-11-18: references set by the librarian (c107683a); Leader fixed a joined heading line. Recheck Must read after TSK-154 merges (apply-plan.md). Dispatch after TSK-154 merges.
- 2026-11-18: dispatched to worker (wave 5, parallel with the other wave-5 task).
- 2026-11-18: submission 132e4bca. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — an added template is planned with `plan_whole`, every template at the request's commit; `plan_taken_out` reuses that whole with one template removed.
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — a held file keeps its template listed and a template with no file left goes; `finish_taken_out` keeps that rule for the re-plan.
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — the restore table (Restore/Remove/Unchanged/Keep, held vs released); B-only files reuse it through `given_back.rs`.
  Wiki: also used wiki/pages/core/history/plans/original-flag.md (an update's Drop keeps the file's own flag, so B-only files use the unapply restore to get the original flag back)
  Wiki: also used wiki/pages/core/history/created-folders.md (an update leaves dropped files' folders, so the taken-out path frees them explicitly)
  Wiki: also used wiki/pages/core/formats/markdown/restore.md (why the update's merge conflicts on a touching edit)
  Wiki: updated wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/unapply-restore.md, wiki/pages/core/history/update-and-unapply.md
  Wiki: saved ~10 min (update-whole.md) | cost ~10 min (why the shared Markdown file conflicted: update.rs vs markdown/restore)
  Proposed: records/build/software-development-and-management/proposed/taken-out-section-next-to-owners-edit.md
- 2026-11-18: review round 1 PASS (non-blocking: 1. a held B-only file keeps B listed, so the next update brings B's parts back into shared files — owner question at milestone triage; 2. `Keep` reasons are lost in the UpdatePlan — for TSK-156's review text; 3. update ↔ unapply now depend on each other and `Parts.taking_out` acts as a flag; 4. `compose`, `plan_whole`, `plan_unapplying` over 20 lines — corrections for triage). Merged eb0ed481; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/plans/update-whole.md — an added template is planned through `plan_whole` with every template at the request's pin; I checked that `plan_taken_out` reuses it with the template removed and `give_back` set.
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — a template with no file left goes from the lock and a held file keeps it listed; `finish_taken_out` keeps that rule (finding 1).
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — the restore table (Restore/Remove/Unchanged/Keep, held vs released); I checked the mapping in `given_back.rs` against it, including Keep(CreatedAndEdited) → released.
  Wiki: also used wiki/pages/testing/probes/history/unapply-probes.md (a template still listed means an update plans it all again, the basis of finding 1), wiki/pages/core/history/created-folders.md, records/design/architecture-management/ADR-022-several-templates-per-project.md §2, .claude/rules/clean-code.md
  Wiki: missing — no page says whether core modules (update ↔ unapply) may depend on each other
  Wiki: saved ~10 min (unapply-probes.md: held file keeps the template listed, so an update re-plans it) | cost ~5 min (whether intra-core module cycles are allowed)
