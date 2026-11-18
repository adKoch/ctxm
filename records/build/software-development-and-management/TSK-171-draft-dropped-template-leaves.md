---
id: TSK-171
title: "Correction: a template a draft drops always leaves the project"
status: submitted
requirement: REQ-009
release: 0.7
milestone: 2
branch: task/TSK-171-draft-drop-leaves
depends_on: [TSK-167, TSK-169]
scope: [crates/core/src/draft/**, crates/core/src/update/files.rs, crates/core/src/update/whole/**, crates/core/src/unapply/given_back.rs, wiki/pages/core/history/ctxm-folder/draft-apply.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-169 worker
approved_by: adam koc (chat, 2026-11-18 — "It should come off a draft list")
---
## Must read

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
