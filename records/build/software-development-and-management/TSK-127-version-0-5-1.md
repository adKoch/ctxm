---
id: TSK-127
title: "Release: version 0.5.1"
status: completed
requirement: REQ-005
release: 0.5.1
milestone: 1
branch: task/TSK-127-version-0-5-1
depends_on: [TSK-124, TSK-125, TSK-126, TSK-128, TSK-129, TSK-130]
scope: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md, wiki/pages/development/packaging/versions.md]
wiki:
  - wiki/pages/development/packaging/install.md   # what `nix run` and `nix build` print, if the install paths fail
  - wiki/pages/development/packaging/gotchas.md   # known packaging traps
  - wiki/pages/development/scripts.md   # the check and release-scenario scripts
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-10 — "Fix in 0.5.1"; v0.5.1 plan)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/development/packaging/versions.md   # the exact files a release task changes, and the API version that stays

## Goal
The built ctxm, its web package and its source archive say they are version 0.5.1, so `v0.5.1-rc.1` can be tagged.

## Acceptance criteria
```gherkin
Scenario: the program says its version
  Given ctxm built from main
  When I run ctxm --version
  Then it prints "ctxm 0.5.1", the source archive is named for 0.5.1, and scripts/check.sh passes

Scenario: the install paths report it
  Given the flake
  When I run `nix run .# -- --version`
  Then it prints "ctxm 0.5.1"
```

## Constraints
- Only the files the wiki page on versions lists; the API contract version (0.4.0, `docs/api/`) is separate and stays.

## Out of scope
- Tags and release records.

## Testing notes
- `nix build .#ctxm`, `result/bin/ctxm --version`; `nix run .# -- --version`; the release scenarios script.

## Release notes
- ctxm reports version 0.5.1.

## Log
- 2026-11-10: written for the v0.5.1 plan.
- 2026-11-10: all other 0.5.1 tasks merged; dispatched to the worker. Note from TSK-126 review: tests/e2e/tests/cli.rs:16 expects "ctxm 0.5.0".
- 2026-11-10: submitted, commit 678b300. Sent to the reviewer.
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly these files: Cargo.toml, Cargo.lock, web/package.json and its lock, cli.rs, scenarios.sh and the docs/packaging.md Size line. The openapi info.version stays.
  Wiki: read wiki/pages/development/packaging/versions.md
  Wiki: saved ~10 min (wiki/pages/development/packaging/versions.md)
- 2026-11-10: review round 1/3 PASS (no findings). Merged into main.
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly Cargo.toml, Cargo.lock (workspace crates), web/package.json and its lock (top and packages.""), cli.rs, scenarios.sh and the docs/packaging.md Size line; openapi info.version is versioned on its own and stays 0.4.0.
  Wiki: read wiki/pages/development/packaging/versions.md
  Wiki: saved ~10 min (wiki/pages/development/packaging/versions.md)
