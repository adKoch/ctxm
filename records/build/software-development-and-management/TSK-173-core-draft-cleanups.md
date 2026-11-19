---
id: TSK-173
title: "Correction: one commit-id rule, one UpdateError mapping, and stale words about held draft files"
status: completed
requirement: REQ-009
release: 0.7
milestone: 3
branch: task/TSK-173-core-cleanups
depends_on: [TSK-171]
scope: [crates/core/src/history/validate.rs, crates/core/src/draft/validate.rs, crates/core/src/apply/mod.rs, crates/core/src/unapply/template.rs, crates/core/src/unapply/remaining.rs, crates/core/src/unapply/given_back.rs, crates/core/src/unapply/mod.rs, crates/core/src/draft/apply.rs, crates/core/src/update/mod.rs, wiki/pages/core/history/ctxm-folder/draft-preview.md, wiki/pages/core/history/plans/unapply-plan/several.md]
wiki:
  - wiki/pages/core/history/ctxm-folder/draft-apply.md   # draft apply, the UpdateError mapping and give_back
  - wiki/pages/core/history/plans/update-whole.md   # `update::planning_failure`, the mapping seen from update
  - wiki/pages/core/history/plans/update-plan.md   # UpdateError variants
  - wiki/pages/core/history/plans/unapply-plan/README.md   # unapply plan and plan identifiers that must not change
  - wiki/pages/core/history/ctxm-folder/draft.md   # the draft file and its commit id
  - wiki/pages/core/history/ctxm-folder/own-layer.md   # unapply own-layer code in scope
  - wiki/pages/development/wiki-pages.md   # editing wiki pages, length and line rules
rounds: { review: 1/3, defect: 0/3 }
found_by: TSK-157, TSK-160, TSK-171 workers and reviewers
approved_by: standing approval (corrections: commit-id-rule-repeated, update-error-mapping-repeated, draft-held-file-comment)
---
## Must read

[worker, reviewer]
- wiki/pages/core/history/ctxm-folder/draft-preview.md   # the page to correct, and `PreviewFile::managed`
- wiki/pages/core/history/plans/unapply-plan/several.md   # the other page to correct; the left-out file wording
- wiki/pages/core/history/ctxm-folder/lock.md   # the lock side of the commit-id rule

[tester]
- wiki/pages/testing/tiers.md   # read only the opening table (before "Shared unit-test doubles"): this correction changes no behaviour, run the minimal tier

## Goal
The core says each rule once and its words match its behaviour: the lock and the draft share one check for a commit
id; the `UpdateError` to `ApplyError` mapping exists once; a draft's left-out files call `given_back::release`
directly (no wrapper named `give_back`); and comments and the draft-preview page no longer say a draft holds a
left-out file. No behaviour changes.

## Acceptance criteria
```gherkin
Scenario: one rule each
  When the code is read
  Then the commit-id check and the UpdateError mapping each exist once, and the give_back wrapper is gone

Scenario: words match behaviour
  When unapply/remaining.rs and wiki/pages/core/history/ctxm-folder/draft-preview.md are read
  Then neither says a draft holds a left-out file, and draft-preview.md names `PreviewFile::managed`

Scenario: nothing changes for users
  Given the existing core, CLI and e2e tests
  When they run
  Then they pass unchanged, and plan identifiers are unchanged

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No behaviour change, no new error message text for users.

## Out of scope
- Renaming `History::sorted()` (touches CLI callers; later).

## Testing notes
- The existing tests are the check; no new behaviour to test.

## Release notes
- (none: internal)

## Log
- 2026-11-19: triaged by the Leader from proposed/commit-id-rule-repeated.md, update-error-mapping-repeated.md,
  draft-held-file-comment.md and the TSK-171 review (give_back wrapper); corrections with standing approval.
- 2026-11-19: references set by the librarian (5e047982). Dispatched to worker (parallel with TSK-162 and the other correction).
- 2026-11-19: submission b2ceada1. Leader accepts the one-line description edit in ctxm-folder/draft-apply.md (it named the removed wrapper). Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — `PreviewFile` listed `UpdatedFile` and `marks` but not `managed`; I added `managed`.
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan/several.md — a template taken out of several gives back its files with `given_back::release`, which releases a file the restore would hold (`Release::Keep`); drafts use the same function.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — the lock checks source and commit as one field rule; I kept that rule word for word and did not edit the page.
  Wiki: also used wiki/pages/development/wiki-pages.md
  Wiki: updated wiki/pages/core/history/ctxm-folder/draft-preview.md, wiki/pages/core/history/plans/unapply-plan/several.md, wiki/pages/core/history/ctxm-folder/draft-apply.md (description only, outside scope:)
  Wiki: saved ~5 min (wiki/pages/core/history/plans/unapply-plan/several.md) | cost ~3 min (finding the proposal texts, already moved out of proposed/ in b0d7d3ce)
- 2026-11-19: review round 1 PASS (no findings). Merged bb538596; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft-preview.md — `PreviewFile` holds the `UpdatedFile` and `marks`; I checked that the page now also names `managed` and does not say a left-out file is held.
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan/several.md — a template taken out of several releases its files with `given_back::release` (`Release::Keep`), and a draft's `GiveBack` is the same function.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — the lock checks source and commit with one field rule (printable ASCII without spaces, not empty); the shared `is_pin_field` keeps it word for word.
  Wiki: also used wiki/pages/core/history/ctxm-folder/draft-apply.md
  Wiki: saved ~3 min (wiki/pages/core/history/plans/unapply-plan/several.md)
