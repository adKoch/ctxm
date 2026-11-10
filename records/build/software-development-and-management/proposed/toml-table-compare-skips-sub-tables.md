---
id:
title: "A TOML table whose sub-tables changed is not taken for unchanged"
status: became TSK-120
requirement: REQ-005
release:
milestone:
branch:
depends_on: []
scope: [crates/core/src/toml/items.rs, crates/core/src/toml/three_way.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, wiki/pages/core/formats/toml/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-119 worker
approved_by:
---
## Goal
The TOML per-key update can end clean while dropping one side's change to a table (against ADR-004). Found with the
TOML random-triple probe of TSK-119 (`wiki/pages/testing/probes/toml-triple-probes.md`): after TSK-119, about 1 in
200 random triples still ends clean where a value-based reference 3-way sees a conflict, all on the per-key path, not
the line fallback. Smallest form:

- base `x = 0\n\n[b]\ndeps = 0\n`, ours `x = 0\n` (the user removed `[b]`), theirs
  `x = 0\n\n[b]\ndeps = 0\n\n[b.c]\nm = 1\n` (the new render added `[b.c]`)
- `TomlHandler::merge` gives `Clean("x = 0\n")`: the new `[b.c]` is lost without a conflict (the line merge of the
  same files conflicts).

It looks like the comparison of two versions of a table (`items::fingerprint`, used by `three_way::decide`) does not
see the table's sub-tables or arrays of tables, so a table counts as unchanged when only those changed; the same
shape shows where one side writes a table inline and the other as `[header]` sections. Outcome wanted: a table
changed on both sides (a removal counts) ends as a conflict, never as a clean update that drops a side's change.

## Acceptance criteria
```gherkin
Scenario: a table the new render extended and the file removed is a conflict
  Given a base with a table, ours without it, and theirs with a new sub-table in it
  When they are merged by the TOML update
  Then the result is a conflict, ours byte for byte inside it
```

## Constraints
- ADR-004, ADR-006. Every existing TOML vector keeps its result.

## Testing notes
- The TOML random-triple probe (`agents/worker/tmp-task/probe` of TSK-119, described in the wiki page above) counts
  `silent_clean` and `wrong_clean`; a style-only difference (inline vs header) in the reference is not data loss.

## Release notes
- A TOML update no longer drops a sub-table one side changed when the other side changed its table.
