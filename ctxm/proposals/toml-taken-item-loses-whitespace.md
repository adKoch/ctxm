---
id:
title: "TOML update: an item taken from the other side keeps its spacing"
status: proposed
requirement: REQ-005
release: later (owner, 2026-11-10 — "Later release")
milestone:
branch:
depends_on: []
scope: [crates/core/src/toml/**, tests/vectors/toml/**, wiki/pages/core/formats/toml/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-119 reviewer
approved_by:
---
## Goal
The TOML random-triple probe (seed 3, case #307; wiki testing/probes/toml-triple-probes.md) showed an update that took
the other side's item writing `env= {` and `[model ]`: spacing was lost, against ADR-006 (formatting kept). Cosmetic,
no value lost. The outcome wanted: an item taken from either side keeps the spacing that side wrote.

## Acceptance criteria
```gherkin
Scenario: spacing survives a taken item
  Given the triple of probe seed 3, case #307
  When it is merged by the TOML update
  Then every line taken from a side keeps that side's spacing
```
