---
id: TSK-113
title: "Fix: JSON numbers with huge exponents compare exactly; conflicts with unusual comma placement fall back; wording; vectors for replace and skip-if-exists"
status: completed
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-113-json-correction-numbers-and-vectors
depends_on: [TSK-107]
scope: [crates/core/src/json/update/**, crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/development/golden-vectors.md, crates/core/src/json/number.rs, crates/core/src/json/tests/**, tests/vectors/json/**, wiki/pages/core/formats/json/**]
wiki:
  - wiki/pages/core/formats/json/README.md   # "numbers compare as exact decimals"
  - wiki/pages/core/formats/json/layout.md   # the lone-surrogate sentence
  - wiki/pages/development/golden-vectors.md   # vector layout
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-105 reviewer
approved_by: standing approval (correction, Leader triage 2026-11-09)
---
## Must read
[worker, reviewer]
- wiki/pages/core/formats/json/README.md   # the JSON handler and its equality rule
- wiki/pages/development/golden-vectors.md   # vector layout

## Goal
Make the JSON handler's documented promises true (TSK-105 review): numbers compare as exact decimals even when the
exponent does not fit in 64 bits (today `1e99999999999999999999` equals `1e99999999999999999998`, so a union drops an
entry and an override does not replace); the wiki says what happens to two different lone surrogates as keys (they
count as one key, so such a file is treated as invalid); ADR-020 §7's golden vectors cover `replace` and
`skip-if-exists` for `.json` as `tests/vectors/toml/` does.

Also (TSK-106 review round 2, Leader decision within ADR-020 §5): an update conflict where a member's comma is not on that
member's own line (a comma at the start of the next line, or on a line of its own) falls back to the line merge, so
keeping any one section of a per-key conflict always leaves valid JSON; json/update.md says that, and its "a side
without the key has an empty section" no longer contradicts the next sentence. That page is at 599 of 600 words:
split it into a folder first.

## Acceptance criteria
```gherkin
Scenario: huge exponents compare exactly
  Given an array with 1e99999999999999999999 and a fragment array with 1e99999999999999999998
  When they are merged
  Then both entries are in the result, and 1e99999999999999999999 still equals 10e99999999999999999998

Scenario: the wiki matches the code
  When I read the JSON pages
  Then they say two different lone surrogates count as one key

Scenario: unusual comma placement falls back
  Given a per-key conflict in a file whose comma sits at the start of the next line, or on a line of its own
  When the project is updated
  Then the whole file is merged by lines, and in every per-key conflict keeping any one section leaves valid JSON

Scenario: vectors for every merge type
  When the golden vectors run
  Then tests/vectors/json/ has replace and skip-if-exists cases and every check passes
```

## Constraints
- Behaviour unchanged for every number that fits today's comparison and every per-key update with commas at the end of member lines; no new dependency.

## Out of scope
- Accepting different lone surrogates as different keys.

## Testing notes
- Core unit tests and golden vectors.

## Release notes
- (none: correction)

## Log
- 2026-11-09: written by the Leader from the TSK-105 review (suggestions 1–3), standing approval. After TSK-107 (json/** is in TSK-106 and TSK-107's scope).
- 2026-11-09: scope extended before start by crates/core/tests/vectors/operations.rs, tests/vectors/README.md, wiki/pages/development/golden-vectors.md (the vector harness; TSK-105 and TSK-106 both stopped on it).
- 2026-11-09: extended by the Leader with the TSK-106 round 2 review suggestion 1 (comma placement → line merge) and the json/update.md split; scope adds crates/core/src/json/update/**. A fix within ADR-020 §5 (rare conflicts become whole-file), standing approval kept.
- 2026-11-09: dispatched to worker (worktree) on main d83af49.
- 2026-11-09: worker submission 5496818; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/core/formats/json/README.md — "Numbers compare as exact decimals, never as f64": the promise this fix makes true for huge exponents (now stated there)
  Wiki: must-read wiki/pages/development/golden-vectors.md — case layout: `operation` file with `merge-type:`, inputs `existing`/`fragment`, one `expected` (followed for the replace and skip-if-exists cases, as in toml/)
  Wiki: read wiki/pages/core/formats/json/layout.md, wiki/pages/core/formats/json/update.md, wiki/guidelines.md (page split rule)
  Wiki: created wiki/pages/core/formats/json/update/conflicts.md
  Wiki: updated wiki/pages/core/formats/json/update/README.md (was update.md), wiki/pages/core/formats/json/README.md, wiki/pages/core/formats/json/layout.md, wiki/pages/core/formats/json/restore.md, wiki/pages/development/golden-vectors.md, wiki/pages/core/formats/line-merge/conflict-markers.md, wiki/pages/core/history/plans/update-plan.md, wiki/pages/core/formats/handler-pitfalls.md
  Wiki: saved ~5 min (golden-vectors.md)
- 2026-11-09: main merged into the branch (b8b8fdc; golden-vectors.md text conflict resolved; handler-pitfalls.md link to json/update/conflicts.md); to the reviewer (round 1/3).
- 2026-11-10: review round 1/3 PASS (interrupted by a usage limit, resumed). Probes: 20,000 number cases, 316,368 comma-layout triples, no invalid section. Non-blocking: three link-only wiki edits outside scope (forced by the split); json-probes.md outdated → librarian; records still name json/update.md → Leader. Merged into main.
  Wiki: must-read wiki/pages/core/formats/json/README.md — "Numbers compare as exact decimals, never as f64": the promise I probed, which now holds whatever the exponent's size
  Wiki: must-read wiki/pages/development/golden-vectors.md — `toml/` and `json/` each have a `replace` and a `skip-if-exists` case, with the `operation` file holding `merge-type:`; I checked the new json cases against the toml ones
  Wiki: read wiki/pages/core/formats/json/layout.md, wiki/pages/core/formats/json/update/README.md, wiki/pages/core/formats/json/update/conflicts.md, wiki/pages/testing/probes/json-probes.md, wiki/pages/development/working-in-worktrees.md
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe)
  Wiki: saved ~10 min (working-in-worktrees.md probe crate recipe; json-probes.md comma-first shapes to try)
