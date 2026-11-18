---
id: TSK-165
title: "Correction: the lock keeps a project's templates in the order they were added"
status: completed
requirement: REQ-009
release: 0.7
milestone: 1
branch: task/TSK-165-lock-added-order
depends_on: [TSK-152]
scope: [crates/core/src/history/**, wiki/pages/core/history/ctxm-folder/lock.md, wiki/pages/core/history/README.md]
wiki:
  - wiki/pages/core/history/ctxm-folder/README.md   # the folder the lock lives in; what else is stored beside it
  - wiki/pages/core/history/README.md   # the page the scope asks to keep true (index of history pages)
  - wiki/pages/testing/probes/history/history-lock-probes.md   # lock round-trip and refusal probes the new tests sit beside
  - wiki/pages/core/history/update-and-unapply.md   # callers that read the templates order (check none sorts again)
rounds: { review: 1/3, defect: 0/3 }
found_by: TSK-153 worker
approved_by: standing approval (correction; proposed/lock-templates-lose-added-order.md)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/ctxm-folder/lock.md   # closest model and the page to correct: templates list, sorting, refusals, version 4 and 5
- wiki/pages/core/history/ctxm-folder/draft.md   # the draft already keeps template names in added order, never sorted (same rule, same words)

## Goal
A project's templates keep the order they were added through every save and read of the lock, so the whole is
flattened in that order (REQ-009 §2.1, ADR-022 §1). Today the history sorts them by name.

## Acceptance criteria
```gherkin
Scenario: the order added survives a round trip
  Given a history whose templates are [b, a], in that order
  When it is saved and read back
  Then the templates are [b, a]

Scenario: a lock of one template is unchanged
  Given a project with one template, lock format 4 or 5
  When it is read and saved
  Then the lock's content equals what 0.7 writes today for it

Scenario: a template listed twice is refused
  Given a lock listing the same template twice
  When it is read
  Then it is refused as before, naming the template

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- Files and folders in the lock stay sorted as today; only the templates list keeps its order.
- No change to update, apply, unapply, CLI or server code.

## Out of scope
- Where a newly added template goes in the list (TSK-154: at the end).

## Testing notes
- Lock round trips with two templates out of name order; one-template locks byte-equal to today's.

## Release notes
- (with TSK-156) A project's templates are combined in the order they were added.

## Log
- 2026-11-18: triaged by the Leader from proposed/lock-templates-lose-added-order.md (TSK-153 worker): a
  correction (unreleased behaviour, one session, serves 0.7), standing approval. Runs before TSK-154.
- 2026-11-18: references set by the librarian (f96599bf); flag: lock.md must stay under the word limit. Dispatched to worker (wave 3, parallel with TSK-158).
- 2026-11-18: submission 54485345. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — "Templates sort by name, files by path, values by name". This was the line to correct; files and values stay as they were.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — the draft keeps template names "in the order they were added (never sorted: it is the flattening order, REQ-009 §2.1)". I used the same wording in lock.md and in the code.
  Wiki: read wiki/pages/core/history/README.md (no change needed: it says nothing about template order)
  Wiki: read wiki/pages/core/history/update-and-unapply.md (nothing there relies on templates being sorted)
  Wiki: updated wiki/pages/core/history/ctxm-folder/lock.md
  Wiki: saved ~5 min (ctxm-folder/lock.md)
- 2026-11-18: review round 1 PASS (non-blocking: `History::sorted()` is now a misleading name; renaming touches update, apply, CLI). Merged 9b32fc0d; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/lock.md — the line "Templates sort by name, files by path, values by name" was the rule to correct. Files and values still sort, and folders are still sorted and deduplicated.
  Wiki: must-read wiki/pages/core/history/ctxm-folder/draft.md — the draft keeps template names "in the order they were added (never sorted: it is the flattening order, REQ-009 §2.1)". The new lock.md line uses the same words.
  Wiki: read wiki/pages/core/history/README.md, wiki/pages/testing/probes/history/history-lock-probes.md
  Wiki: also used wiki/pages/core/history/update-and-unapply.md (to check that callers do not re-sort)
  Wiki: saved ~5 min (ctxm-folder/lock.md)
