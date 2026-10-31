---
id: TSK-067
title: "Release: version 0.2.0"
status: submitted
requirement: REQ-002
release: 0.2
milestone: 2
branch: task/TSK-067-version-0-2-0
depends_on: []
scope: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md]
wiki:
  - wiki/pages/development/packaging-gotchas.md   # notices go stale after a Cargo.lock change; run notices.sh if the check fails
  - wiki/pages/development/working-in-worktrees.md   # Cargo.lock handling in a worktree
  - wiki/pages/development/scripts.md   # scripts/check.sh steps and what each checks
  - wiki/pages/testing/e2e.md   # tests/e2e cli.rs and release scenarios.sh carry the version
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — v0.2 plan "approved"; the release's version per the release process)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/rust-workspace.md   # version is set once in [workspace.package]; `--version` prints it
- wiki/pages/development/packaging.md   # the Nix build and the release-source archive name carry the version

## Goal
The built ctxm, its web UI package and its source archive say they are version 0.2.0, so the release candidate
`v0.2.0-rc.1` can be tagged on the commit that carries it.

## Acceptance criteria
```gherkin
Scenario: the program says its version
  Given ctxm built from main
  When I run ctxm --version
  Then it prints "ctxm 0.2.0"

Scenario: one version everywhere
  Given the workspace, the web UI package and the Nix build
  When I look for the version they carry
  Then each says 0.2.0, and the packaged source archive is named for 0.2.0

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- No other change. Test data that only happens to contain "0.1.0" (e.g. the TOML merge fixtures) stays as it is.

## Out of scope
- Tags, release records and changelogs (the Leader's).

## Testing notes
- `nix build .#ctxm` and `result/bin/ctxm --version`; the release scenarios script against the packaged binary.

## Release notes
- ctxm reports version 0.2.0.

## Log
- 2026-10-31: written by the Leader: the workspace and web package still say 0.1.0 and `--version` prints 0.1.0;
  the RC needs 0.2.0 (the Leader does not edit code). Librarian references before dispatch.
- 2026-10-31: librarian batch 2bf1a1a set `wiki:` and Must read (no flags). Gap: no page says which files carry the version (web package, e2e tests, release scenarios script). Dispatched to worker (worktree).
