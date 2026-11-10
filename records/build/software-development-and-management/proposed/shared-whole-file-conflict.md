---
id:
title: "The whole-file conflict of the JSON and TOML updates is written once"
status: became TSK-121
requirement: REQ-005
release:
milestone:
branch:
depends_on: []
scope: [crates/core/src/merge/**, crates/core/src/json/update/fallback.rs, crates/core/src/toml/conflict.rs, wiki/pages/core/formats/line-merge/conflict-markers.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-119 worker
approved_by:
---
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
```

## Constraints
- No change in behaviour; every vector keeps its result.

## Release notes
- None (internal clean-up).
