---
id:
title: "A TOML conflict found per key is never turned into a clean line merge"
status: became TSK-119
requirement: REQ-005
release:
milestone:
branch:
depends_on: []
scope: [crates/core/src/toml/three_way.rs, crates/core/src/toml/conflict.rs, crates/core/src/toml/mod.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, wiki/pages/core/formats/toml/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-115 worker
approved_by:
---
## Goal
The TOML update has the shape TSK-115 fixed for JSON: when its per-key merge finds a conflict it cannot mark
(`Conflicts::gave_up` in `crates/core/src/toml/conflict.rs`), `toml::three_way::merge` returns `None` and
`toml/mod.rs` falls back to `merge_lines` over the whole file. `diffy` can merge such a file clean and drop a side's
deletion (`wiki/pages/core/formats/handler-pitfalls.md`, `diffy` 0.4), so a conflict the TOML merge saw can end as a
clean update, against ADR-004. No reproduction was searched for; a random-triple probe like the JSON one
(`wiki/pages/testing/probes/json-probes.md`) would show whether it happens. A conflict the per-key merge has seen
should end as a conflict, as JSON now does (`wiki/pages/core/formats/json/update/conflicts.md`).

## Acceptance criteria
```gherkin
Scenario: an unmarkable TOML conflict is never clean
  Given a base, ours and theirs whose TOML per-key merge finds a conflict it cannot mark
  When they are merged by the TOML update
  Then the result is a conflict, ours byte for byte inside it
```

## Out of scope
- `merge_lines` itself.
