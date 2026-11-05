---
id: TSK-088
title: "Release: version 0.4.0"
status: completed
requirement: REQ-004
release: 0.4
milestone: 2
branch: task/TSK-088-version-0-4-0
depends_on: [TSK-081, TSK-082, TSK-083, TSK-084, TSK-085, TSK-086, TSK-087]
scope: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, tests/e2e/tests/cli.rs, tests/e2e/release/scenarios.sh, docs/packaging.md, wiki/pages/development/packaging.md]
wiki:
  - wiki/pages/development/packaging-gotchas.md   # traps of the source archive and the Nix build
  - wiki/pages/development/scripts.md   # check.sh and the release scenarios
  - wiki/pages/testing/e2e.md   # the release scenarios script
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-01 — REQ-004 "approved"; v0.4 plan "approved")
---
## Must read
### [worker, reviewer, tester]
- wiki/pages/development/packaging.md   # section Versions: the files that carry the version

## Goal
The built ctxm, its web package and its source archive say they are version 0.4.0, so `v0.4.0-rc.1` can be tagged.

## Acceptance criteria
```gherkin
Scenario: the program says its version
  Given ctxm built from main
  When I run ctxm --version
  Then it prints "ctxm 0.4.0", the source archive is named for 0.4.0, and scripts/check.sh passes
```

## Constraints
- Only the files wiki `development/packaging.md` "Versions" lists; the API contract version is separate.

## Out of scope
- Tags and release records.

## Testing notes
- `nix build .#ctxm`, `result/bin/ctxm --version`; the release scenarios script.

## Release notes
- ctxm reports version 0.4.0.

## Log
- 2026-11-01: written by the Leader with the v0.4 plan; submitted after final testing, before the RC.
- 2026-11-01: librarian batch d62a6ec set `wiki:` and Must read. Flags: no editor model page until TSK-085 (recheck TSK-086/087 Must read after it merges); web-ui/screens/ is full (10 items).
- 2026-11-05: submitted by the Leader after final testing round 1 (only DEF-005 left, fixed by TSK-104); final testing round 2 retests DEF-005 and checks the 0.4.0 binary. Dispatched to worker (worktree).
- 2026-11-05: scope extended by the Leader: wiki/pages/development/packaging.md (its Versions section says the API contract is 0.2.0 since 0.3; 0.4 raised it to 0.3.0, owner-approved).
- 2026-11-05: submitted f6ca38c (build, lint, test, check-wiki ok; nix build: `ctxm 0.4.0`, 7,844,952 bytes; ctxm-0.4.0-source.tar.gz; scenarios.sh 31 ok).
- Wiki: must-read wiki/pages/development/packaging.md — "Versions" lists the files that carry the version (Cargo.toml workspace.package, Cargo.lock, web/package.json and lock top + packages."", cli.rs and scenarios.sh expectations, the docs/packaging.md Size line); I changed exactly those.
- Wiki: read wiki/pages/development/packaging-gotchas.md
- Wiki: updated wiki/pages/development/packaging.md (Versions: API contract 0.3.0 since 0.4)
- Wiki: saved ~5 min (development/packaging.md)
- 2026-11-05: to reviewer, review round 1/3.
- 2026-11-05: review round 1/3: PASS on f6ca38c (no findings; the reviewer's own nix build prints `ctxm 0.4.0`).
- Wiki: must-read wiki/pages/development/packaging.md — "Versions" lists exactly which files carry the program version and says the API contract version is kept separately; I compared the diff against that list.
- Wiki: read wiki/pages/development/packaging.md
- Wiki: saved ~5 min (development/packaging.md)
