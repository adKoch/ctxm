---
id: TSK-053
title: Packaging docs name both LGPL ways of shipping and the untested aarch64 target
status: completed
requirement: REQ-001
release: 0.1
milestone: 5
branch: task/TSK-053-packaging-wording
depends_on: [TSK-051]
scope: [docs/packaging.md, scripts/notices/libgit2.txt, scripts/notices/about.toml, THIRD-PARTY-NOTICES, wiki/pages/development/packaging.md]
wiki:
  - wiki/pages/development/scripts.md   # when scripts/notices.sh regenerates THIRD-PARTY-NOTICES and what check-notices compares
  - wiki/pages/development/working-in-worktrees.md   # branch and worktree handling
  - wiki/pages/development/wiki-pages.md   # the page edit is in scope: form and checks
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-021 reviewer]
approved_by: standing approval (correction); LGPL approach chosen by the owner 2026-10-13 ("Source archive (Recommended)")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/development/packaging.md   # the page to correct (LGPL archive, notices generation, about.toml); closest model

## Goal
The packaging docs and the libgit2 notice describe the chosen LGPL 2.1 approach exactly for both ways a binary may be
shipped, and do not claim support for a target nobody has built.

## Acceptance criteria
```gherkin
Scenario: both ways of shipping the source are named
  Given the source archive is shipped in the same bundle as the binary, or published on the same download page
  When docs/packaging.md and the libgit2 notice in THIRD-PARTY-NOTICES are read
  Then they cite LGPL 2.1 §6(a) for the bundle and §6(d) for the download page

Scenario: aarch64 is not claimed as tested
  Given no aarch64 binary has been built or checked
  When the packaging docs and the notices configuration list targets
  Then aarch64 is marked declared but untested

Scenario: the packaging page states why notices went stale
  Given TSK-049's branch had no check-notices and merged into main before TSK-021
  When the "Gotchas met" part of wiki/pages/development/packaging.md is read
  Then the cause it gives for the stale notices matches that history

Scenario: the notices stay current
  When scripts/check.sh runs
  Then every step passes
```

## Constraints
- Behaviour unchanged: no change to the binary, the source archive's content, dependencies or the generator logic.
- THIRD-PARTY-NOTICES changes only by regenerating it.

## Out of scope
- Building or testing an aarch64 binary. A §6(c) written offer (not chosen).

## Testing notes
- Read docs/packaging.md and the libgit2 part of THIRD-PARTY-NOTICES; `scripts/check.sh` passes.

## Release notes
- Packaging docs state how the libgit2 source is provided for each way of shipping, and that aarch64 is untested.

## Log
- 2026-10-13: written by the Leader from the TSK-021 review's suggestions 1 and 2 after the owner chose the source
  archive. Correction with standing approval; wave 3 after TSK-051 (shared THIRD-PARTY-NOTICES).
- 2026-10-13: librarian batch f01ba16 set `wiki:` and Must read (no flags; packaging.md to be checked after the task for the §6(a)/(d) wording and aarch64 note). Waits for TSK-051.
- 2026-10-13: scenario 4 added from the TSK-051 review (non-blocking issue 1, passed verbatim to the worker).
  Dispatched to worker (worktree), milestone 5 wave 3.
- 2026-10-13: submission a9ba4e3 (packaging.md, libgit2.txt, about.toml comment, notices regenerated, wiki page;
  check.sh ok). Worker's lines:
  Wiki: must-read wiki/pages/development/packaging.md — `packages.release-source` is the archive that satisfies the LGPL, and libgit2.txt is the explicit xdiff paragraph that render.mjs puts into THIRD-PARTY-NOTICES, so the change is made there and regenerated
  Wiki: read wiki/pages/development/wiki-pages.md
  Wiki: updated wiki/pages/development/packaging.md (6(a)/6(d) on release-source, aarch64 declared but untested, corrected cause of the stale notices)
  Wiki: saved ~5 min (wiki/pages/development/packaging.md)
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1 PASS on a9ba4e3. Non-blocking: three rewrapped lines exceed the prose width
  (docs/packaging.md:61, wiki/pages/development/packaging.md:18 and :41) → librarian maintenance batch for the wiki
  page; the docs line left as is. Reviewer's lines:
  Wiki: must-read wiki/pages/development/packaging.md — `packages.release-source` is the LGPL source archive, and THIRD-PARTY-NOTICES is rendered from scripts/notices/libgit2.txt and checked by check-notices. So a change to the notice has to be made in libgit2.txt and then regenerated.
  Wiki: read wiki/pages/development/wiki-pages.md
  Wiki: saved ~3 min (wiki/pages/development/packaging.md)
- 2026-10-13: merged into main.
