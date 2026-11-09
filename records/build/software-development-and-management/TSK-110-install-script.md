---
id: TSK-110
title: "Install: a script that builds ctxm and puts it on the PATH; nix run and nix profile documented"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-110-install-script
depends_on: []
scope: [scripts/install.sh, flake.nix, docs/packaging.md, docs/setup.md, docs/scripts.md, wiki/pages/development/**]
wiki:
  - wiki/pages/development/packaging/versions.md   # the files that carry the version the script must print
  - wiki/pages/development/working-in-worktrees.md   # shell limits, temporary files for a script test
  - wiki/pages/architecture/workspace.md   # ADR-009: one static binary
  - wiki/pages/development/web-toolchain.md   # how the web UI is built into the binary
  - wiki/pages/development/web-gotchas.md   # read-only store and Vite traps in a build
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/packaging/README.md   # closest model: the flake outputs, the static binary and its notices
- wiki/pages/development/scripts.md   # how scripts run from the host or inside nix develop
[worker, reviewer]
- wiki/pages/development/packaging/gotchas.md   # refused shell words, host tools, clean-system runs

## Goal
The owner can run `ctxm` from any folder after one documented step: "script to build it and put it into path/bin"
(owner, 2026-11-09), and `nix profile install` / `nix run` from the flake as documented alternatives (REQ-005 §2.4).

## Acceptance criteria
```gherkin
Scenario: the script installs ctxm
  Given a checkout and a bin folder on the PATH (by default ~/.local/bin)
  When I run scripts/install.sh
  Then it builds the release binary with the web UI and puts ctxm in that folder, and ctxm --version prints 0.5's version from another folder

Scenario: another folder, and an older ctxm
  When I run it with another target folder, or ctxm is already there
  Then it installs there, replacing the older ctxm, and says where it put it and whether that folder is on the PATH

Scenario: nix
  When I run nix run .# -- --version, or nix profile install as docs/packaging.md says
  Then ctxm runs

Scenario: failure leaves the old one
  Given the build fails
  When I run the script
  Then it exits non-zero and an installed ctxm is unchanged
```

## Constraints
- Works from the host or inside `nix develop`, as every script does (CLAUDE.md). The installed binary is the same
  static binary `nix build` makes (ADR-009), with its notices reachable as packaging.md describes.
- Never writes outside the chosen folder; never edits shell profiles.

## Out of scope
- home-manager and NixOS modules (REQ-005 §2.4, not chosen).

## Testing notes
- Run the script into a temporary folder; `nix run`. A full Nix build is slow: once per check, not per scenario.

## Release notes
- `scripts/install.sh` builds ctxm and puts it on your PATH; `nix run` and `nix profile install` are documented.

## Log
- 2026-11-09: written by the Leader from REQ-005 §2.4. Wave 1, milestone 2.
- 2026-11-09: librarian release-start batch 3e23980 set wiki: and Must read. Dispatched to worker (worktree), wave 1.
- 2026-11-09: worker submission 636a265; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/development/packaging/README.md — packages.default is the static musl binary with LICENSE and THIRD-PARTY-NOTICES in share/doc/ctxm; the script installs that exact output
  Wiki: must-read wiki/pages/development/scripts.md — every script re-enters nix develop through common.sh; install.sh uses common.sh for die/REPO_ROOT but skips ensure_devshell, and that is now documented
  Wiki: must-read wiki/pages/development/packaging/gotchas.md — refused shell words; I avoided them, and git commands had to be run alone
  Wiki: read wiki/pages/development/packaging/versions.md
  Wiki: updated wiki/pages/development/packaging/README.md (apps.default, Install section), wiki/pages/development/scripts.md (install.sh exception and table row), wiki/pages/development/packaging/gotchas.md (worktree-agent refusals of variables in script commands; nix profile into a throwaway profile), wiki/pages/development/README.md (index line)
  Wiki: saved ~10 min (packaging/README.md) | cost ~10 min (worktree-isolation refusals: commands with $VAR in a script's args or env, or chained with git, are refused; worked around with literal paths or a script file, now in gotchas.md)
- 2026-11-09: review round 1/3 PASS (three non-blocking suggestions: empty folder left after a failed build into a new folder; "is on your PATH" does not see an earlier ctxm on the PATH, e.g. ~/.nix-profile/bin/ctxm; the worktree-shell line in packaging/gotchas.md belongs in working-in-worktrees.md). Merged into main. Suggestion 2 → proposed/install-path-shadowed-ctxm.md for milestone triage; suggestion 3 → the librarian's maintenance batch.
  Wiki: must-read wiki/pages/development/packaging/README.md — packages.default is the static musl ctxm-cli binary with LICENSE and THIRD-PARTY-NOTICES in share/doc/ctxm; I checked that the script installs exactly `nix build .#ctxm`'s bin/ctxm.
  Wiki: must-read wiki/pages/development/scripts.md — every script re-enters `nix develop` through common.sh; I checked that install.sh's exception (only `nix build`) is written down there and in docs/scripts.md.
  Wiki: must-read wiki/pages/development/packaging/gotchas.md — agent shells refuse some commands; I ran the failure probe from a script file with a stub `nix` instead of editing the source.
  Wiki: read wiki/guidelines.md, wiki/pages/development/packaging/versions.md, wiki/pages/development/working-in-worktrees.md
  Wiki: saved ~5 min (packaging/versions.md: why 0.4.0 is the expected version before the release task)
