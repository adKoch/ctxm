---
id: TSK-075
title: "Release: version 0.3.0"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-075-version-0-3-0
depends_on: [TSK-068, TSK-069, TSK-070, TSK-071, TSK-072, TSK-073, TSK-074]
scope: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md]
wiki:
  - wiki/pages/development/packaging-gotchas.md   # clean-system run
  - wiki/pages/development/scripts.md   # check.sh and the release scenarios
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/packaging.md   # section Versions: every file that carries the program version; the API's is separate

## Goal
The built ctxm, its web package and its source archive say they are version 0.3.0, so `v0.3.0-rc.1` can be tagged.

## Acceptance criteria
```gherkin
Scenario: the program says its version
  Given ctxm built from main
  When I run ctxm --version
  Then it prints "ctxm 0.3.0", the source archive is named for 0.3.0, and scripts/check.sh passes
```

## Constraints
- No other change; test data that only contains a version string stays.

## Out of scope
- Tags and release records (the Leader's). The API contract's `info.version` (TSK-072).

## Testing notes
- `nix build .#ctxm`, `result/bin/ctxm --version`; the release scenarios script.

## Release notes
- ctxm reports version 0.3.0.

## Log
- 2026-10-31: written by the Leader with the v0.3 plan; submitted after final testing, before the RC.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-11-01: final testing passed; submitted and dispatched to worker (worktree). References set by librarian batch 713ef27.
- 2026-11-01: submission 4a3a48e (version strings only, 12 lines; `ctxm --version` "ctxm 0.3.0"; binary 7,464,024
  bytes; source archive ctxm-0.3.0; scenarios.sh 22 ok; check.sh ok; API contract 0.2.0 left as is). Worker's lines:
  Wiki: must-read wiki/pages/development/packaging.md — section Versions lists every file that carries the program version (Cargo.toml, Cargo.lock, web package files, cli.rs, scenarios.sh, the docs/packaging.md size line); the API's info.version is separate
  Wiki: read wiki/pages/development/packaging.md
  Wiki: saved ~10 min (packaging.md Versions)
- 2026-11-01: dispatched to reviewer, review round 1.
- 2026-11-01: review round 1 PASS on 4a3a48e, no findings (version strings only; `nix build` → "ctxm 0.3.0",
  7,464,024 bytes). Reviewer's lines:
  Wiki: must-read wiki/pages/development/packaging.md — section Versions lists every file that carries the program version (Cargo.toml, Cargo.lock, web package files, cli.rs, scenarios.sh, the docs/packaging.md size line) and keeps openapi.yaml info.version separate; I used it to confirm the diff is complete and that the docs/api leftovers are correct.
  Wiki: read wiki/pages/development/packaging.md
  Wiki: saved ~10 min (packaging.md Versions)
- 2026-11-01: merged into main.
