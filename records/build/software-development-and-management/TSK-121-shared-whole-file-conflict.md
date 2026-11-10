---
id: TSK-121
title: "The whole-file conflict of the JSON and TOML updates is written once"
status: submitted
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-121-shared-whole-file-conflict
depends_on: []
scope: [crates/core/src/merge/**, crates/core/src/json/update/fallback.rs, crates/core/src/toml/conflict.rs, wiki/pages/core/formats/line-merge/conflict-markers.md, wiki/pages/core/formats/json/update/conflicts.md, wiki/pages/core/formats/toml/update.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-119 worker
approved_by: standing approval (correction, behaviour unchanged; Leader triage 2026-11-10)
---
## Must read

## Goal
The JSON update (`crates/core/src/json/update/fallback.rs`, TSK-115) and the TOML update
(`crates/core/src/toml/conflict.rs`, TSK-119) each hold the same function that writes a whole-file conflict (the
three whole texts between the markers, in the file's line ending, a side without a final break given one) and the
same "a clean line merge becomes that conflict" step. TSK-119's scope did not reach the JSON file or the shared merge
module, so the TOML copy repeats the JSON one, against the clean-code rule "don't repeat logic"
(`.claude/rules/clean-code.md` §17). One copy keeps the two updates from drifting apart. Behaviour unchanged.

## Acceptance criteria
```gherkin
Scenario: the JSON and TOML updates keep their whole-file conflicts
  Given the vectors update-unmarkable-conflict-is-a-whole-file-conflict in tests/vectors/json and tests/vectors/toml
  When the vectors run
  Then both keep their expected results

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- No change in behaviour; every vector keeps its result.
- Runs alongside TSK-120: do not change `crates/core/src/toml/items.rs`, `three_way.rs` or the TOML tests and vectors.

## Out of scope
- Any change to when the whole-file conflict is used.

## Testing notes
- Golden vectors and core unit tests; `scripts/check.sh`.

## Release notes
- None (internal clean-up).

## Log
- 2026-11-10: triaged by the Leader from proposed/shared-whole-file-conflict.md: correction (behaviour unchanged, one worker session, serves the release) → standing approval, same wave as TSK-120 (code scopes apart). Scope adds the JSON and TOML wiki pages that describe the conflict. Librarian references before dispatch.
