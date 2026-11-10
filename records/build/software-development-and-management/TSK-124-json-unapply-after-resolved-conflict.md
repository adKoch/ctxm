---
id: TSK-124
title: "JSON unapply after a resolved conflict takes the template's keys out"
status: working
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
rounds: { review: 0/3, defect: 0/3 }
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
Scenario: unapply after a resolved conflict
  Given the steps above, up to and including ctxm resolve
  When the template is unapplied
  Then "Bash(git status)" and the template's hook are gone, the project's own allow entries and "model" stay,
  And env.LEVEL "mine" stays (a local edit)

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
