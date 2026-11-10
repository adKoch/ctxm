---
id: TSK-112
title: "Release: version 0.5.0"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-112-version-0-5-0
depends_on: [TSK-105, TSK-106, TSK-107, TSK-108, TSK-109, TSK-110, TSK-111, TSK-113, TSK-114, TSK-115, TSK-116, TSK-117, TSK-118, TSK-119, TSK-120, TSK-121, TSK-122]
scope: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md, wiki/pages/development/packaging/versions.md]
wiki:
  - wiki/pages/development/packaging/install.md   # the --version check on the built binary and `nix run`
  - wiki/pages/development/packaging/gotchas.md   # flake build quirks (agent shells refuse `eval`/`source` words)
  - wiki/pages/development/working-in-worktrees.md   # shell limits in the task worktree
  - wiki/pages/development/scripts.md   # scripts/check.sh, the minimal tier
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved"; v0.5 plan "Approved")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/development/packaging/versions.md   # the exact files a release task changes, and the API version that stays

## Goal
The built ctxm, its web package and its source archive say they are version 0.5.0, so `v0.5.0-rc.1` can be tagged.

## Acceptance criteria
```gherkin
Scenario: the program says its version
  Given ctxm built from main
  When I run ctxm --version
  Then it prints "ctxm 0.5.0", the source archive is named for 0.5.0, and scripts/check.sh passes

Scenario: the install paths report it
  Given the flake
  When I run `nix run .# -- --version`
  Then it prints "ctxm 0.5.0"
```

## Constraints
- Only the files the wiki page on versions lists; the API contract version (0.4.0, `docs/api/`) is separate and stays.

## Out of scope
- Tags and release records.

## Testing notes
- `nix build .#ctxm`, `result/bin/ctxm --version`; `nix run .# -- --version`; the release scenarios script.

## Release notes
- ctxm reports version 0.5.0.

## Log
- 2026-11-10: written by the Leader after final testing passed (planned in the v0.5 plan as "proposed until after final testing"). Librarian references before dispatch.
- 2026-11-10: librarian batch d64b6bb set wiki: and Must read. Dispatched to worker (worktree).
- 2026-11-10: worker submission f4f626b; to the reviewer (round 1/3). ctxm --version and nix run print 0.5.0; source archive ctxm-0.5.0-source.tar.gz; binary 7,935,064 bytes.
  Wiki: must-read wiki/pages/development/packaging/versions.md — the exact list of files that carry the program version (Cargo.toml, Cargo.lock, web/package.json + lock top and packages."", cli.rs, scenarios.sh, the docs/packaging.md size line); openapi info.version stays separate
  Wiki: read wiki/pages/development/packaging/install.md
  Wiki: also used wiki/pages/development/packaging/gotchas.md (agent shells refuse the word `source`, so I built the archive through the `release-source` output name)
  Wiki: saved ~5 min (packaging/versions.md)
- 2026-11-10: review round 1/3 PASS (no findings; scripts/check.sh ok; only the versions.md files changed; API contract stays 0.4.0). Merged into main.
  Wiki: must-read wiki/pages/development/packaging/versions.md — a release task changes exactly Cargo.toml, Cargo.lock, web/package.json + lock (top and packages.""), cli.rs, scenarios.sh and the docs/packaging.md Size line; openapi info.version stays separate
  Wiki: read wiki/pages/development/packaging/versions.md
  Wiki: saved ~5 min (packaging/versions.md)
