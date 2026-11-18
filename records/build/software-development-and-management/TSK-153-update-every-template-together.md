---
id: TSK-153
title: "Core: update plans every template of a project together"
status: submitted
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-153-update-together
depends_on: [TSK-151, TSK-152]
scope: [crates/core/src/update/**, crates/core/src/apply/plan.rs, crates/core/src/apply/identity.rs, crates/core/src/unapply/identity.rs, wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/history/plans/apply-identifier.md, wiki/pages/core/history/update-and-unapply.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve")
---
## Must read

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
  Then the plan, its files and its identifier equal what 0.6 planned for the same library and project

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
