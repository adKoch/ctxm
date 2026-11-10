---
id:
title: "TOML update: a table the new render emptied stays a table"
status: became TSK-122
requirement: REQ-005
release:
milestone:
branch:
depends_on: []
scope: [crates/core/src/toml/three_way.rs, crates/core/src/toml/tests/**, tests/vectors/toml/**, wiki/pages/core/formats/toml/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-120 worker
approved_by:
---
## Goal
The TOML random-triple probe (wiki testing/probes/toml-triple-probes.md), after TSK-120, still counts about 1 in 7,000
triples `wrong_clean` (seed 3, 50,000 triples: 7; seeds 7 and 11, 100,000 each: 16 and 12), all of one shape: the
file writes a table as dotted keys (`b.deps = 3`), the new render removes the table's last key but keeps the table
(`[b]` with nothing in it). The update ends clean with `b` gone from the file: the new render's empty table is lost
(the reference value is `b = {}`, the result has no `b`). Smallest form: base `c.env = "s2"\n`, ours the same,
theirs `[c]\n` → `Clean("")`. No conflict is hidden, but the result differs from what the new render asked for.
Outcome wanted: a table the new render keeps, even empty, is still in the file after the update.

## Acceptance criteria
```gherkin
Scenario: an emptied table the file writes as dotted keys is kept
  Given a base and ours with `c.env = "s2"`, and theirs with an empty `[c]`
  When they are merged by the TOML update
  Then the result still has the table `c`
```
