---
id: TSK-134
title: "Release: version 0.6.0"
status: completed
requirement: REQ-006
release: 0.6
milestone: 3
branch: task/TSK-134-version-0-6-0
depends_on: [TSK-131, TSK-132, TSK-133]
scope: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md, wiki/pages/development/packaging/versions.md]
wiki:
  - wiki/pages/development/packaging/install.md   # what `nix run` and `nix build` print, if the install paths fail
  - wiki/pages/development/packaging/gotchas.md   # known packaging traps
  - wiki/pages/development/scripts.md   # the check and release-scenario scripts
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-16 — "Release 0.6 now")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/development/packaging/versions.md   # the exact files a release task changes, and the API version that stays

## Goal
The built ctxm, its web package and its source archive say they are version 0.6.0, so `v0.6.0-rc.1` can be tagged.

## Acceptance criteria
```gherkin
Scenario: the program says its version
  Given ctxm built from main
  When I run ctxm --version
  Then it prints "ctxm 0.6.0", the source archive is named for 0.6.0, and scripts/check.sh passes

Scenario: the install paths report it
  Given the flake
  When I run `nix run .# -- --version`
  Then it prints "ctxm 0.6.0"
```

## Constraints
- Only the files the wiki page on versions lists; the API contract version (0.5.0 since TSK-131, `docs/api/`) is separate and stays.

## Out of scope
- Tags and release records.

## Testing notes
- `nix build .#ctxm`, `result/bin/ctxm --version`; `nix run .# -- --version`; the release scenarios script.

## Release notes
- ctxm reports version 0.6.0.

## Log
- 2026-11-16: owner "Release 0.6 now". References copied from TSK-127 (same files). Dispatched to worker.
- 2026-11-16: submission 8fd57f7. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly Cargo.toml, Cargo.lock (by cargo), web/package.json and package-lock.json (top and packages.""), cli.rs, scenarios.sh and the "Size (<version>, x86_64)" line of docs/packaging.md; openapi info.version stays
  Wiki: updated wiki/pages/development/packaging/versions.md (API contract 0.5.0 since 0.6, TSK-131)
  Wiki: saved ~10 min (wiki/pages/development/packaging/versions.md)
- 2026-11-16: review round 1: PASS. Merged into main.
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly Cargo.toml, Cargo.lock (cargo-rewritten), web/package.json + package-lock.json (top and packages.""), cli.rs, scenarios.sh and the docs/packaging.md Size line; openapi info.version stays
  Wiki: read wiki/pages/development/packaging/versions.md
  Wiki: saved ~10 min (wiki/pages/development/packaging/versions.md)
