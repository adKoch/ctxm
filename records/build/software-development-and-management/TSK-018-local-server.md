---
id: TSK-018
title: "`ctxm serve`: the local server implementing the API contract"
status: proposed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-018-local-server
depends_on: [TSK-017, TSK-046, TSK-019]
scope: [crates/server/** (new), Cargo.toml, Cargo.lock, crates/cli/** (the `serve` command only), tests/e2e/**, docs/**, wiki/pages/server/**]
wiki:
  - wiki/pages/server/README.md   # the server page TSK-017 rewrites from the contract
  - wiki/pages/cli/README.md   # how a command is added; `serve` is wired like the others
  - wiki/pages/architecture/ports-and-adapters.md   # the ports the server wires to the core
  - wiki/pages/security/README.md   # localhost binding, review before code runs
  - wiki/pages/architecture/modes.md   # local vs hosted rules
  - wiki/pages/cli/output-and-exit-codes.md   # escaping and exit-code meanings the API reuses
  - wiki/pages/cli/porcelain.md   # fixed words of classifying fields
  - wiki/pages/core/history/resolve.md   # resolve semantics the endpoint maps to
  - wiki/pages/development/rust-workspace.md   # adding the server crate
  - wiki/pages/testing/e2e.md   # sandbox and fixtures for a server e2e test
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002, ADR-008)
---
## Must read (provisional; the librarian revises it when the outline is written in full)

[worker, reviewer, tester]
- wiki/pages/server/README.md   # the contract's summary: operations, security, CLI-only commands
- wiki/pages/architecture/ports-and-adapters.md   # closest model: the core's ports and the adapters that wire them

[worker, reviewer]
- wiki/pages/cli/README.md   # the CLI only wires adapters to the core; the `serve` command joins it
- wiki/pages/security/README.md   # localhost binding and review before code runs

## Goal
(Outline; written in full when TSK-017's contract is reviewed.) `ctxm serve` runs the local server on localhost and
answers every operation of the contract from the local library and registered projects, through the same core as the
CLI.

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 2, in parallel with TSK-019.
- 2026-10-12: re-cut: the core additions move to TSK-046 (wave 2, with TSK-019); TSK-018 follows in wave 3 and serves TSK-019's built files.
