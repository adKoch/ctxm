---
id: TSK-018
title: "`ctxm serve`: the local server implementing the API contract"
status: proposed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-018-local-server
depends_on: [TSK-017]
scope: [crates/server/** (new), Cargo.toml, Cargo.lock, crates/cli/** (the `serve` command only), tests/e2e/**, docs/**, wiki/pages/server/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002, ADR-008)
---
## Goal
(Outline; written in full when TSK-017's contract is reviewed.) `ctxm serve` runs the local server on localhost and
answers every operation of the contract from the local library and registered projects, through the same core as the
CLI.

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 2, in parallel with TSK-019.
