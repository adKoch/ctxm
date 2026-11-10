---
id: TSK-118
title: "Fix: install compares the ctxm that runs with the installed one, not folders"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-118-install-compares-binaries
depends_on: [TSK-116]
scope: [scripts/install.sh, docs/packaging.md, wiki/pages/development/packaging/README.md]
wiki:
  - wiki/pages/development/packaging/gotchas.md   # packaging pitfalls seen so far
  - wiki/pages/development/scripts.md   # script conventions
  - wiki/pages/testing/tiers.md   # which checks a script change needs
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-116 reviewer
approved_by: standing approval (fix within the owner's TSK-116 decision, Leader triage 2026-11-10)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/packaging/README.md   # "Install (TSK-110)": what install.sh does and why (the model to extend)

## Goal
`scripts/install.sh` names "another ctxm that runs first" by comparing PATH folders. When an earlier folder holds a
link to the ctxm just installed, the script says another ctxm runs first, though the new one runs (TSK-116 review).
The message should name another ctxm only when the ctxm that runs by name is a different file from the installed one,
as the owner asked: "Name the other ctxm that runs first" (2026-11-10).

## Acceptance criteria
```gherkin
Scenario: a link to the installed ctxm is not another ctxm
  Given an earlier PATH folder holding a link to the ctxm the script installs
  When I run scripts/install.sh
  Then it says the installed ctxm runs from any folder and names no other ctxm

Scenario: a different ctxm earlier on the PATH is still named
  Given an earlier PATH folder with a different ctxm
  When I run scripts/install.sh
  Then it names that ctxm with its version, as before
```

## Constraints
- TSK-110 and TSK-116: write only into the chosen folder, never edit shell profiles, create the folder only after a
  successful build.

## Out of scope
- Anything else the script does.

## Testing notes
- A stub `nix` probe (wiki packaging/gotchas.md); on this NixOS host the probe PATH needs /run/current-system/sw/bin.

## Release notes
- (part of TSK-116's line)

## Log
- 2026-11-10: written by the Leader from the TSK-116 review (suggestion 1), standing approval within the owner's TSK-116 decision. References copied from TSK-116 (same area). Dispatched to worker (worktree).
- 2026-11-10: dispatched to worker (worktree) on main 926f140.
- 2026-11-10: worker submission 218ae4c; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/development/packaging/README.md — "Install (TSK-110)": install.sh uses `type -P ctxm` to find which ctxm runs by name and names another one (it compared folders with `pwd -P`); I changed the check to compare files with `-ef`.
  Wiki: also used wiki/pages/development/packaging/gotchas.md (how to probe with a stub `nix`)
  Wiki: updated wiki/pages/development/packaging/README.md (now says files are compared with `-ef`, so a link is not another ctxm)
  Wiki: saved ~10 min (packaging/gotchas.md stub-nix probe recipe)
- 2026-11-10: review round 1/3 PASS (stub-nix probe, every case right; the new "<link> leads to the installed ctxm" message is within scope; nitpick: packaging/README.md:28 is ~130 characters → librarian). Merged into main.
  Wiki: must-read wiki/pages/development/packaging/README.md — "Install (TSK-110)": install.sh uses `type -P ctxm` to find the ctxm that runs by name and names another one; a failed build leaves the old ctxm and creates no folder (TSK-116).
  Wiki: also used wiki/pages/development/packaging/gotchas.md (stub-nix probe recipe for the success paths with fake ctxm folders)
  Wiki: saved ~10 min (packaging/gotchas.md stub-nix probe recipe)
