---
id: TSK-124
title: "JSON unapply after a resolved conflict: tests for the behaviour as built"
status: completed
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-124-json-unapply-after-resolve
depends_on: []
scope: [crates/core/src/json/**, crates/core/src/unapply/**, crates/core/tests/vectors/**, tests/vectors/json/**, tests/vectors/README.md, tests/e2e/tests/cli_json_journey.rs, wiki/pages/core/formats/json/**]
wiki:
  - wiki/pages/core/history/resolve.md   # what `ctxm resolve` writes to the lock and the stored copies
  - wiki/pages/core/history/update-and-unapply.md   # the unapply's merge semantics and refusals
  - wiki/pages/core/history/ctxm-folder/lock.md   # the lock fields an unapply reads
  - wiki/pages/testing/probes/json-triple-probes.md   # random-triple probe for update and unapply
  - wiki/pages/development/golden-vectors/README.md   # how to add vectors and run them
  - wiki/pages/core/formats/json/README.md   # the handler overview and merge types
rounds: { review: 2/3, defect: 0/3 }
found_by:
  - Leader (2026-11-10, owner's install smoke test of v0.5.0)
approved_by: adam koc (chat, 2026-11-10 — "Fix in 0.5.1")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/core/formats/json/restore.md   # the unapply as built (closest model; the clash rule that holds files back)
- wiki/pages/core/formats/json/update/conflicts.md   # how conflicts are marked or left unmarkable
- wiki/pages/core/history/resolve.md   # what the resolved state leaves in the lock and the stored copies

## Goal
After a `.json` file's update conflict was resolved by hand and marked with `ctxm resolve`, `ctxm unapply` takes the
template's keys and array entries out of it and keeps the project's own keys and local edits, as it does for a file
with no conflict history (ADR-020 §6, REQ-005 §4). Today such a file is left unchanged by unapply.

Settled 2026-11-10 by the Leader after the worker's exception (option C): the observed result is the rule as built,
not a defect. After `ctxm resolve` the history cannot tell a resolution from an ordinary edit, and an edit inside a
key the template added keeps the whole file with the reason printed (wiki json/restore.md). This task now pins that
behaviour with tests: scenario 1 states the kept result, scenarios 2 and 3 the restores.

Observed on v0.5.0 (sandbox home, local library):
1. Template `base` (folder add): `.claude/settings.json` with `permissions.allow` `["Bash(ls)", "Bash(git status)"]`,
   a Stop hook and `"model"`; the project's file has its own `allow` entries and `"model"`. Apply: correct.
2. The template changes the hook command and the project adds an `allow` entry; `ctxm update`: both kept.
3. The template adds `"env": {"LEVEL": "1"}`; update. Then the project sets `LEVEL` to `"mine"`, the template to
   `"theirs"`; update → CONFLICT. Hand edit keeping `"LEVEL": "mine"` and the template's current hook; `ctxm resolve`.
4. `ctxm unapply`, confirmed: `CLAUDE.md` is removed, but `.claude/settings.json` is unchanged —
   `"Bash(git status)"`, the hook and `env` all stay.

## Acceptance criteria
```gherkin
Scenario: unapply after a resolution that kept the project's value inside a key the template added
  Given the steps above, up to and including ctxm resolve
  When the template is unapplied
  Then the file is kept as it is with the line saying why (your edits conflict with removing the template's part),
  And its original stays in .ctxm/, and ctxm unapply --take-original on that file gives the original back

Scenario: a resolution that took the template's value
  Given a conflict on a key resolved by keeping the template's value for it
  When the template is unapplied
  Then that key is taken out as the template's, and the project's other keys and edits stay

Scenario: no conflict history behaves as before
  Given a JSON file applied, with or without local edits, and never conflicted
  When the template is unapplied
  Then the result is as in 0.5.0 (the original byte for byte when unedited; local edits kept)

Scenario: vectors and checks
  When scripts/check.sh runs
  Then golden vectors in tests/vectors/json/ cover the scenarios above, and every check passes
```

## Constraints
- ADR-020 §6 is the rule; ADR-002 (no IO in the core).
- Other formats' unapply behaves exactly as before.
- A file ctxm cannot take apart safely is never silently half-restored: unapply then keeps the file and says so, as
  it does today for its other refusals.

## Out of scope
- The array-entry conflict on update (TSK-125).
- Update and apply behaviour.

## Testing notes
- Reproduce with the CLI in a temporary HOME (steps above); golden vectors for the unapply operation; `scripts/check.sh`.

## Release notes
- `ctxm unapply` takes a template's JSON keys and entries out also after a conflict on that file was resolved.

## Log
- 2026-11-10: written from proposed/json-unapply-after-resolved-conflict.md; owner "Fix in 0.5.1".
- 2026-11-10: librarian references set (531ee1f). Gaps: no page says what `ctxm resolve` leaves as the stored render/original in the lock, in terms a JSON unapply can rely on. Dispatched to the worker.
- 2026-11-10: worker exception (input-required): scenario 1 conflicts with the rule in json/restore.md (an edit inside a key the template added keeps the file); after resolve the history cannot tell a resolution from an edit; scenario 2 already passes. Options A (change the rule for all JSON files), B (resolve records the resolution; resolve/history scope), C (keep the behaviour, add tests, correct scenario 1).
  Wiki: must-read wiki/pages/core/formats/json/restore.md — an edit inside a key the template added is a conflict that keeps the file and holds the original
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a conflict found per key stays a conflict, even where the line merge would come out clean
  Wiki: must-read wiki/pages/core/history/resolve.md — resolve only clears the lock's `conflicted` flag; no managed file or stored copy is written
  Wiki: also used wiki/pages/core/history/plans/update-plan.md (the rendered copy is always the new render), wiki/pages/core/history/plans/unapply-restore.md
  Wiki: saved ~15 min (resolve.md, update-plan.md: they showed at once that the history keeps no trace of a resolution)
- 2026-11-10: Leader decision, within ADR-020 §6 and the wiki rule: C. The smoke test's unapply did print "kept as it is" (the Leader had hidden the output). Scenario 1 rewritten to the kept result; goal note added. Back to the worker.
- 2026-11-10: submitted, commit 62e093b (tests, vectors and the wiki section only; no product code). Sent to the reviewer.
  Wiki: must-read wiki/pages/core/formats/json/restore.md — an edit inside a key the template added is a conflict that keeps the file and holds the original
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a conflict found per key stays a conflict even when the line merge comes out clean (why the kept vector has an expected-conflict through the line fallback)
  Wiki: must-read wiki/pages/core/history/resolve.md — resolve only clears the lock's `conflicted` flag and writes no stored copy, so after resolve a resolution looks like an ordinary edit
  Wiki: also used wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/history/plans/unapply-restore.md, tests/vectors/README.md
  Wiki: updated wiki/pages/core/formats/json/restore.md (section "After a resolved conflict")
  Wiki: saved ~15 min (resolve.md, update-plan.md: what the history keeps after a resolve)
- 2026-11-10: review round 1/3: CHANGES REQUESTED (1 blocking: the builder `resolved_keeping` is 27 lines and mixes steps; cli_json_journey.rs grows to 253 lines with no exception comment). Back to the worker, review round 2/3.
  Wiki: must-read wiki/pages/core/formats/json/restore.md — an edit inside a key the template added keeps the whole file with the original held; the new section "After a resolved conflict" matches what the tests pin
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a conflict found per key stays a conflict even when the line merge is clean, which explains the kept vector's `expected-conflict` through the line fallback
  Wiki: must-read wiki/pages/core/history/resolve.md — resolve writes only the lock with the flag cleared, never a stored copy, so a resolution looks like an ordinary edit (confirms the claim in the new restore.md section)
  Wiki: also used wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/history/ctxm-folder/lock.md (originals at `.ctxm/base/<path>`), tests/vectors/README.md (`restore-json`: base = render, ours = file, theirs = original)
  Wiki: missing — no wiki page says that test builders and helpers fall under the 20-line function limit and not the 30-line test-function allowance (note saved at /home/adam/projects/context-manager/agents/reviewer/clean-code-test-builders.md)
  Wiki: saved ~10 min (resolve.md: what resolve leaves behind)
- 2026-11-10: resubmitted, commit 5028a42 (on 62e093b). Sent to the reviewer, round 2/3.
  Wiki: must-read wiki/pages/core/formats/json/restore.md — an edit inside a key the template added is a conflict that keeps the file and holds the original
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a conflict found per key stays a conflict even when the line merge comes out clean
  Wiki: must-read wiki/pages/core/history/resolve.md — resolve only clears the lock's `conflicted` flag and writes no stored copy
  Wiki: read .claude/rules/clean-code.md (rules 1, 2, 3, 11 and Exceptions), records/build/software-development-and-management/proposed/README.md
  Wiki: updated wiki/pages/core/formats/json/restore.md (round 1; no change this round)
  Wiki: missing — clean-code.md is not a wiki page, and no wiki page says that named test builders follow the 20-line function limit and only test functions may reach 30 (the reviewer marked it "[wiki: not covered]")
  Wiki: cost ~5 min (looking at a sample proposal for the file-size correction format)
  Proposed: records/build/software-development-and-management/proposed/json-journey-e2e-file-size.md
- 2026-11-10: review round 2/3 PASS (1 non-blocking: the constants `LEVEL_1`/`LEVEL_MINE` at cli_json_journey.rs:216-217 sit between helpers). Merged into main.
  Wiki: must-read wiki/pages/core/formats/json/restore.md — keeping the project's value inside a key the template added keeps the file and holds the original; the scenario-1 test still checks exactly that
  Wiki: must-read wiki/pages/core/formats/json/update/conflicts.md — a conflict found per key stays a conflict even when the line merge is clean (unchanged vectors from round 1)
  Wiki: must-read wiki/pages/core/history/resolve.md — resolve only clears the flag, so a resolution looks like an ordinary edit; the new ours-section step reproduces such a hand edit
  Wiki: also used .claude/rules/clean-code.md (rules 1, 3 and 11, Exceptions)
  Wiki: missing — no wiki page says that test builders follow the 20-line function limit (my note: /home/adam/projects/context-manager/agents/reviewer/clean-code-test-builders.md)
  Wiki: saved ~5 min (resolve.md)
  Proposed: records/build/software-development-and-management/proposed/json-journey-e2e-file-size.md (filed by the worker; I checked it and it is consistent)
