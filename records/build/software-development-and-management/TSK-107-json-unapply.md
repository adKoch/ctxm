---
id: TSK-107
title: "Core: JSON unapply takes the template's keys and entries out"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-107-json-unapply
depends_on: [TSK-106]
scope: [crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/development/golden-vectors.md, crates/core/src/unapply/restore.rs, crates/core/src/unapply/tests/**, crates/core/src/json/**, tests/vectors/json/**, wiki/pages/core/history/**, wiki/pages/core/formats/**]
wiki:
  - wiki/pages/core/formats/handler-pitfalls.md   # line endings, overlapping edits (moved from Must read for the JSON page)
  - wiki/pages/core/formats/json/layout.md   # layout choices of new entries (TSK-105)
  - wiki/pages/core/formats/README.md   # lists the JSON pages of TSK-105 and TSK-106
  - wiki/pages/core/history/plans/unapply-plan.md   # the request, held originals and history after a restore
  - wiki/pages/core/history/plans/original-flag.md   # the original executable flag a restore keeps
  - wiki/pages/core/formats/toml/update.md   # the per-key merge a restore reuses as merge_file
  - wiki/pages/core/formats/line-merge/conflict-markers.md   # a conflict at a key
  - wiki/pages/core/history/update-and-unapply.md   # the 3-way rules of update and unapply together
  - wiki/pages/testing/probes/section-merge-probes.md   # edits next to the template's part (reviewer)
  - wiki/pages/cli/unapply-command.md   # what the command shows and the exit codes
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/history/plans/unapply-restore.md   # closest model: the restore merge and the table of situations
- wiki/pages/core/formats/markdown/restore.md   # Markdown's restore section by section, the model for per key
[worker, reviewer]
- wiki/pages/core/formats/json/README.md   # the JSON handler (TSK-105): parser, edit plan by byte range, layout, equality for union
[worker, tester]
- wiki/pages/development/golden-vectors.md   # vectors for unapply cases
[tester]
- wiki/pages/testing/probes/history/unapply-probes.md   # probing unapply: held files, snapshots

## Goal
`ctxm unapply` of a `.json` file takes out what the template put in (keys and array entries) and keeps the project's
own keys and entries and its local edits, as Markdown does section by section (REQ-005 §3, ADR-020 §6, ADR-016).

## Acceptance criteria
```gherkin
Scenario: the template's part comes out
  Given a .mcp.json that had my server "a" before the template added server "b", and I since added server "c"
  When I unapply the template
  Then the file has "a" and "c" and not "b"

Scenario: array entries come out, mine stay
  Given permissions.allow with my entry and the template's entries
  When I unapply
  Then only my entry is left

Scenario: a value the template overrode comes back
  Given json-override changed "model" from my value, and I did not edit it since
  When I unapply
  Then "model" has my original value

Scenario: a clash is shown, never lost
  Given I edited a key the template's part also set
  When I unapply
  Then the result keeps my edit or is a conflict at that key, never silently dropped; golden vectors and scripts/check.sh pass
```

## Constraints
- ADR-016 (unapply restores fully, keeps local edits where they merge) and ADR-020 §6.
- Other formats unapply exactly as before.

## Out of scope
- The API, web UI and docs (TSK-108).

## Testing notes
- Golden vectors for unapply cases and core unit tests.

## Release notes
- `ctxm unapply` takes a template's keys and entries out of JSON files and keeps yours.

## Log
- 2026-11-09: written by the Leader from REQ-005 and ADR-020. Wave 3, milestone 1.
- 2026-11-09: librarian batch 3e23980 set wiki: and Must read. After TSK-105 merges, add its JSON page under core/formats/ to Must read (librarian flag).
- 2026-11-09: Must read: wiki/pages/core/formats/json/README.md replaces handler-pitfalls.md (moved to wiki:), as the librarian flagged after TSK-105.
- 2026-11-09: scope extended before start by crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/development/golden-vectors.md (the vector harness; TSK-105 and TSK-106 both stopped on it).
- 2026-11-09: note before dispatch: wiki/pages/core/formats/json/update.md is at 599/600 words; if this task changes it, split it into a folder first (TSK-106 review).
- 2026-11-09: dispatched to worker (worktree), wave 3, on main a35acf7.
- 2026-11-09: worker submission d890265 (no product logic change: the restore already uses the JSON per-key merge; tests, 14 vectors, `restore-json` operation, json/restore.md); to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — non-Markdown files use the update's merge_file (base rendered, ours disk, theirs stored base), and a conflict is Keep(Conflict) with the original held
  Wiki: must-read wiki/pages/core/formats/markdown/restore.md — the model: template parts go, the user's parts stay, an edited template part conflicts; vectors use a restore-* operation with base render, ours disk, theirs original
  Wiki: must-read wiki/pages/core/formats/json/README.md — said the unapply still used the line merge until TSK-107 (now corrected); equality for union is by JSON value
  Wiki: must-read wiki/pages/development/golden-vectors.md — operations.rs maps `operation:` names; a new format adds its operations there
  Wiki: also used wiki/pages/core/formats/json/update.md (per-key decisions, conflict shape)
  Wiki: created wiki/pages/core/formats/json/restore.md
  Wiki: updated wiki/pages/core/formats/json/README.md, wiki/pages/core/formats/README.md, wiki/pages/core/history/plans/unapply-restore.md, wiki/pages/core/history/update-and-unapply.md, wiki/pages/development/golden-vectors.md
  Wiki: saved ~15 min (core/history/plans/unapply-restore.md — the restore goes through merge_file, so I knew the JSON merge was already used)
- 2026-11-09: review round 1/3 PASS (100,000 probe cases; 1 wrong clean result of ~51,000). Non-blocking: (1) a per-key conflict that cannot be marked falls back to merge_lines over the whole file, which can return Clean: the template's keys stay and the unapply reports Restore (silently resolved, against ADR-004; from TSK-106, also affects update; repro in agents/reviewer/json-silent-clean-repro/) → fix task TSK-115; (2) restore.md Known limits should mention the whole-file fallback → TSK-115; (3) the restore-json alias is fine. Merged into main.
  Wiki: must-read wiki/pages/core/history/plans/unapply-restore.md — a clean merge is `Restore` and releases the history (both copies go); a conflict is `Keep(Conflict)` and holds the original. This is why a wrong clean result (finding 1) matters.
  Wiki: must-read wiki/pages/core/formats/markdown/restore.md — the model: a template part only the render has goes unless the user edited it (conflict), and a part only the user has stays. The JSON page follows it.
  Wiki: must-read wiki/pages/core/formats/json/README.md — array entries compare as JSON values. The reference merge in my probe compares them by value too.
  Wiki: also used agents/reviewer/json-handler-probes.md (probe crate setup, TSK-106 fallback shapes), wiki/pages/development/working-in-worktrees.md (probe crates), wiki/pages/core/formats/handler-pitfalls.md (diffy 0.4)
  Wiki: missing the diffy 0.4 3-way merge can line up a rewritten block as new lines plus a deletion both sides made, which gives a clean result that drops the other side's deletion (handler-pitfalls.md has no entry for this)
  Wiki: saved ~20 min (agents/reviewer/json-handler-probes.md — the probe design and the reference merge came straight from it)
