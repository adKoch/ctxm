---
id: TSK-001
title: Workspace skeleton, CLI stub and golden-vector harness
status: working
requirement: REQ-001
release: 0.1
milestone: 1
branch: task/TSK-001-workspace-skeleton
depends_on: []
scope: [Cargo.toml, Cargo.lock, rustfmt.toml, clippy.toml, crates/core/**, crates/cli/**, tests/vectors/README.md, docs/scripts.md, docs/setup.md, wiki/pages/development/**, wiki/pages/testing/**]
wiki:
  - wiki/pages/testing/golden-vectors.md   # why vectors exist and what they should cover
  - wiki/pages/testing/tiers.md   # what scripts/check.sh and scripts/test.sh must run
  - wiki/pages/architecture/ports-and-adapters.md   # the core stays free of adapters
  - wiki/pages/development/README.md   # index of pages this task updates
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, 2026-10-11)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/development/rust-workspace.md   # workspace structure, dependency and branch rules
- wiki/pages/architecture/workspace.md   # crates, dependency direction, approved crates, single-binary rule
- wiki/pages/development/golden-vectors.md   # vector layout the harness must implement; record the final naming here
- wiki/pages/development/scripts.md   # which script runs build, lint, test and check-wiki

## Goal
Every later task has a place to put its code and a way to prove merge behaviour with data: a Rust workspace with the
core and CLI crates, a `ctxm` binary that answers `--version` and `--help`, and a harness that runs the golden vectors
in `tests/vectors/<format>/` as part of `scripts/test.sh`.

## Acceptance criteria
```gherkin
Scenario: the checks run on the workspace
  Given a fresh clone
  When the owner runs scripts/check.sh
  Then build, lint, test and check-wiki report ok, and none of them is skipped

Scenario: the CLI answers
  When the owner runs `ctxm --version`
  Then it prints the version of the workspace

Scenario: a golden vector case is run
  Given a case folder under tests/vectors/<format>/ with its inputs, the operation and the expected output
  When scripts/test.sh runs
  Then the case is reported by its folder name and fails when the actual output differs from the expected one

Scenario: the vector layout is documented
  When a worker adds a vector case
  Then tests/vectors/README.md says which files a case has and how a case expects a conflict
```

## Constraints
- The core crate depends on no adapter, filesystem, git, terminal or network crate (ADR-002); the CLI depends on the
  core, never the other way round.
- Approved dependencies for this task: `clap`, `tempfile` (dev only). Anything else → Exception.
- The vector format must express: one or more inputs (e.g. `base`, `ours`, `theirs`, or an existing file and a
  fragment), the operation and strategy, and the expected output or an expected conflict.
- `.claude/rules/clean-code.md` applies.

## Out of scope
- Any format handler or merge logic (TSK-002 onward); the harness may use a trivial placeholder operation to prove
  itself, removed or replaced by TSK-002.

## Testing notes
Run `scripts/check.sh` from a plain host shell; run the built binary with `--version` and `--help`; add a deliberately
wrong expected output to a placeholder case and see it fail by name.

## Release notes
Rust workspace with the `ctxm` CLI stub and the golden-vector test harness.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 1, wave 1).
- 2026-10-11: librarian references batch f1fa611 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), branch task/TSK-001-workspace-skeleton from main @ f1fa611.
