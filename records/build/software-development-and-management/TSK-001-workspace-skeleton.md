---
id: TSK-001
title: Workspace skeleton, CLI stub and golden-vector harness
status: completed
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-10-11: submission dd6f9ad on task/TSK-001-workspace-skeleton. Worker's lines:
  Wiki: must-read wiki/pages/development/rust-workspace.md — workspace has core/cli crates and a new dependency needs task confirmation
  Wiki: must-read wiki/pages/architecture/workspace.md — clap and tempfile (dev) are approved; core knows no adapters; cli depends on core
  Wiki: must-read wiki/pages/development/golden-vectors.md — vector layout is tests/vectors/<format>/, and the first task records the file naming and runner
  Wiki: must-read wiki/pages/development/scripts.md — scripts/test.sh runs the vectors, and scripts/check.sh runs build, lint, test and check-wiki
  Wiki: read wiki/pages/testing/golden-vectors.md, wiki/pages/testing/tiers.md
  Wiki: also used wiki/pages/architecture/ports-and-adapters.md (skimmed via the workspace page rule)
  Wiki: updated wiki/pages/development/golden-vectors.md (case file naming, runner, placeholders), wiki/pages/development/rust-workspace.md (members, workspace.package, rustfmt/clippy config), wiki/pages/development/scripts.md (stale "build skipped" line), wiki/pages/development/README.md, docs/scripts.md
  Wiki: saved ~10 min (development/golden-vectors.md told me the layout was mine to decide and record) | cost ~3 min (looking up why rustfmt wrapped the chains narrowly; that is the default small-heuristics setting)
- 2026-10-11: open with the owner: license (worker assumed MIT in Cargo.toml).
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (1 blocking: clippy too-many-arguments threshold counts `self`, stricter than clean-code rule 4; 3 non-blocking). Reviewer's lines:
  Wiki: must-read wiki/pages/development/rust-workspace.md — a new crate dependency is confirmed by the task that adds it (clap and tempfile match TSK-001's approved list)
  Wiki: must-read wiki/pages/architecture/workspace.md — core depends on nothing of cli, server or adapters; tempfile is dev only
  Wiki: must-read wiki/pages/development/golden-vectors.md — the first task that adds vectors records the case file naming and the runner here (done)
  Wiki: must-read wiki/pages/development/scripts.md — scripts/check.sh runs the minimal tier; Rust steps are skipped without Cargo.toml (now no step skips)
  Wiki: also used wiki/pages/testing/golden-vectors.md, wiki/pages/testing/tiers.md, .claude/rules/clean-code.md, .claude/rules/verification.md
  Wiki: missing — how clippy's too-many-arguments threshold relates to clean-code rule 4 (receiver counted). Note saved in agents/reviewer/clippy-too-many-arguments.md for the librarian
  Wiki: cost ~5 min (checking whether clippy counts `self` in too-many-arguments)
- 2026-10-11: findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission 3becc65 (all 4 findings addressed). Worker's lines:
  Wiki: updated wiki/pages/development/rust-workspace.md (what clippy enforces and what review covers), wiki/pages/development/golden-vectors.md (output visibility, unknown keys)
  Wiki: saved ~0 min | cost ~2 min (the worktree shell rejected multi-command bash lines, so I used Edit)
- 2026-10-11: dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: PASS (1 nitpick: wrap the long intro line of tests/vectors/README.md when next touched). Reviewer's lines:
  Wiki: must-read wiki/pages/development/rust-workspace.md — a new crate dependency is confirmed by the task that adds it; the edited Code style line now describes the clippy limit correctly
  Wiki: must-read wiki/pages/architecture/workspace.md — core depends on nothing of cli, server or adapters (unchanged in this round)
  Wiki: must-read wiki/pages/development/golden-vectors.md — this task records the case naming and the runner there; it now also records output visibility and the unknown-key rule
  Wiki: must-read wiki/pages/development/scripts.md — scripts/check.sh runs the minimal tier and scripts/test.sh passes its arguments to cargo test, so `-- --nocapture` works as documented
  Wiki: also used .claude/rules/clean-code.md (rules 4, 14, 17)
  Wiki: saved ~5 min (round 1 note agents/reviewer/clippy-too-many-arguments.md, so no need to re-probe clippy)
- 2026-10-11: merged into main (309db45); scripts/check.sh on main: all ok. Tested at the milestone 1 test.
