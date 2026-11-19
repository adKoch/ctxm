---
id: TSK-164
title: "Release: version 0.7.0"
status: completed
requirement: REQ-009
release: 0.7
milestone: 4
branch: task/TSK-164-version-0-7-0
depends_on: [TSK-151, TSK-152, TSK-153, TSK-154, TSK-155, TSK-156, TSK-157, TSK-158, TSK-159, TSK-160, TSK-161, TSK-162, TSK-163, TSK-165, TSK-166, TSK-167, TSK-168, TSK-169, TSK-170, TSK-171, TSK-172, TSK-173]
scope: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md, wiki/pages/development/packaging/versions.md]
wiki:
  - wiki/pages/development/packaging/install.md   # what `nix run` and `nix build` print, if the install paths fail
  - wiki/pages/development/packaging/gotchas.md   # known packaging traps
  - wiki/pages/development/scripts.md   # the check and release-scenario scripts
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-18 — REQ-009 "Approve"; the version task is part of the approved 0.7 plan)
---
## Must read

[worker, reviewer, tester]
- wiki/pages/development/packaging/versions.md   # the exact files a release task changes, and the API version that stays

## Goal
The built ctxm, its web package and its source archive say they are version 0.7.0, so `v0.7.0-rc.1` can be tagged.

## Acceptance criteria
```gherkin
Scenario: the program says its version
  Given ctxm built from main
  When I run ctxm --version
  Then it prints "ctxm 0.7.0", the source archive is named for 0.7.0, and scripts/check.sh passes

Scenario: the install paths report it
  Given the flake
  When I run `nix run .# -- --version`
  Then it prints "ctxm 0.7.0"
```

## Constraints
- Only the files the wiki page on versions lists; the API contract version (0.6.0 since TSK-162, `docs/api/`) is
  separate and stays.

## Out of scope
- Tags and release records.

## Testing notes
- `nix build .#ctxm`, `result/bin/ctxm --version`; `nix run .# -- --version`; the release scenarios script.

## Release notes
- ctxm reports version 0.7.0.

## Log
- 2026-11-19: written by the Leader; references copied from TSK-134 (same files). Dispatch after the milestone-3 test.
- 2026-11-19: dispatched to worker (milestone 3 tested).
- 2026-11-19: submission cb60ed4e. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly Cargo.toml, Cargo.lock, web/package.json + package-lock.json, cli.rs, scenarios.sh and the docs/packaging.md Size line. The API contract version (openapi.yaml) stays.
  Wiki: updated wiki/pages/development/packaging/versions.md — added API contract 0.6.0 since 0.7 (TSK-162); how the Size line is measured; the source archive is the flake output `release-source`, not `source`; reviewed date set to 2026-11-19
  Wiki: saved ~5 min (versions.md) | cost ~2 min (the name of the source archive's flake output)
- 2026-11-19: review round 1: CHANGES REQUESTED (blocking: the Size bullet split the info.version bullet in versions.md, so its check-api line now reads wrong). Sent back to the worker (review round 2/3).
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly Cargo.toml, Cargo.lock, web/package.json + package-lock.json (top and packages.""), cli.rs, scenarios.sh and the docs/packaging.md Size line; openapi.yaml's info.version is separate and stays
  Wiki: read wiki/pages/development/packaging/versions.md
  Wiki: saved ~5 min (versions.md: the file list made the scope check direct)
- 2026-11-19: round-2 submission 5d063eb2 (versions.md bullet order). Sent to reviewer (round 2).
  Wiki: must-read wiki/pages/development/packaging/versions.md — the API contract version in openapi.yaml stays separate from the program version and is not compared by check-api.sh. That is the sentence I moved back.
  Wiki: updated wiki/pages/development/packaging/versions.md (bullet order fixed)
  Wiki: saved ~0 min | cost ~0 min
- 2026-11-19: review round 2 PASS. Merged 09e1400a; scripts/check.sh passed on main.
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly Cargo.toml, Cargo.lock, web/package.json + package-lock.json, cli.rs, scenarios.sh and the docs/packaging.md Size line; the API contract version in openapi.yaml stays separate and check-api.sh does not compare it with the program's
  Wiki: read wiki/pages/development/packaging/versions.md
  Wiki: saved ~1 min (versions.md) | cost ~0 min
