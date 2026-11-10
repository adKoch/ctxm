---
id: TSK-116
title: "Install: say when another ctxm comes earlier on the PATH"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-116-install-names-earlier-ctxm
depends_on: [TSK-110]
scope: [scripts/install.sh, docs/packaging.md, wiki/pages/development/packaging/README.md]
wiki:
  - wiki/pages/development/packaging/gotchas.md   # packaging pitfalls seen so far
  - wiki/pages/development/scripts.md   # script conventions
  - wiki/pages/testing/tiers.md   # which checks a script change needs
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-110 reviewer
approved_by: adam koc (chat, 2026-11-10 — "Yes, in 0.5 (Recommended)")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/packaging/README.md   # "Install (TSK-110)": what install.sh does and why (the model to extend)

## Goal
`scripts/install.sh` says the target folder "is on your PATH" when the folder is listed, even if another `ctxm`
(for example `~/.nix-profile/bin/ctxm` from the documented `nix profile` route) comes earlier and is the one that
runs. The message should tell the user which `ctxm` will run. Also, a failed build into a new folder leaves that
empty folder behind; nothing should be left (TSK-110 reviewer suggestions 1 and 2).

## Acceptance criteria
```gherkin
Scenario: an earlier ctxm on the PATH is named
  Given another ctxm earlier on the PATH than the target folder
  When I run scripts/install.sh
  Then it installs and says that the other ctxm runs first, naming its path

Scenario: a failed build leaves nothing
  Given a target folder that does not exist and a build that fails
  When I run the script
  Then it exits non-zero and the folder was not created
```

## Release notes
- (see Goal)

## Log
- 2026-11-10: written by the Leader from the proposed item after the owner's "Yes, in 0.5 (Recommended)". Librarian references before dispatch.
- 2026-11-10: librarian batch 8e82dab set wiki: and Must read. Dispatched to worker (worktree).
- 2026-11-10: worker submission 7129b74; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/development/packaging/README.md — install.sh stages the binary under a temporary name, runs --version on it, then mv's it over ctxm, so a failed build leaves the old one. I kept that model and moved the folder creation after the build.
  Wiki: read wiki/pages/development/packaging/gotchas.md (the stub-nix probe of the failure path)
  Wiki: updated wiki/pages/development/packaging/README.md (Install: PATH check and folder creation, TSK-116), wiki/pages/development/packaging/gotchas.md (stub for the success paths)
  Wiki: saved ~10 min (packaging/gotchas.md, the stub-nix probe technique)
- 2026-11-10: review round 1/3 PASS (11 stub-nix probes). Non-blocking: (1) first_other_ctxm compares folders, not binaries: a link elsewhere on the PATH to the installed ctxm is reported as "another ctxm runs first" (harmless, misleading) → TSK-118; (2) gotchas.md description outside scope, allowed. Merged into main.
  Wiki: must-read wiki/pages/development/packaging/README.md — install.sh stages the binary under a temporary name, runs `--version` on it and `mv`s it over `ctxm`, so a failed build or broken binary leaves the old one; I checked the change keeps this and adds "creates no folder".
  Wiki: read wiki/pages/development/packaging/gotchas.md (stub-nix probe), wiki/pages/development/scripts.md (shell clean-code limits, install.sh does not enter the dev shell)
  Wiki: missing — a probe PATH on this NixOS host must include /run/current-system/sw/bin (with /usr/bin:/bin only, the script exits 127); noted in /home/adam/projects/context-manager/agents/reviewer/stub-nix-probe-path.md for the librarian
  Wiki: saved ~10 min (packaging/gotchas.md, stub-nix probe) | cost ~2 min (the NixOS PATH for the stub)
