---
id: TSK-123
title: "scripts/install.sh takes --help as the target folder"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-123-install-help
depends_on: []
scope: [scripts/install.sh, docs/packaging.md, docs/scripts.md, wiki/pages/development/packaging/install.md]
wiki:
  - wiki/pages/development/packaging/README.md   # the flake's outputs and where install fits
  - wiki/pages/development/scripts.md   # install.sh is the one script that skips nix develop; script conventions
  - wiki/pages/development/packaging/gotchas.md   # agent shells refuse commands with `eval`/`source` words
  - wiki/pages/testing/tiers.md   # minimal tier the worker runs; wiki check when a page changes
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - Leader (2026-11-10, while drafting REL-v0.5.0-rc.1)
approved_by: adam koc (chat, 2026-11-10 — "Yes, in 0.5")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/development/packaging/install.md   # the page this task edits: install.sh's no-broken-install behaviour (TSK-110, 116, 118) that must stay

## Goal
`scripts/install.sh --help` builds ctxm and installs it into a new folder named `--help` in the current folder ("installed ctxm 0.4.0: <checkout>/--help/ctxm"). Any argument that starts with `-` is taken as the folder, so a user who asks for help gets a stray folder and a binary instead. Outcome wanted: `--help` / `-h` print the usage and change nothing; another argument starting with `-` is refused with the usage, nothing built or written.

## Acceptance criteria
```gherkin
Scenario: asking for help changes nothing
  When I run scripts/install.sh --help (or -h)
  Then it prints the usage, exits 0, builds nothing and creates no folder

Scenario: an unknown option is refused
  When I run scripts/install.sh --target x
  Then it exits 1 naming the option, and creates no folder
```

## Constraints
- The install behaviour for a folder argument stays as it is (TSK-110, TSK-116, TSK-118).

## Out of scope
- Other install options.

## Testing notes
- Run the script with `--help`, `-h` and an unknown option from a temporary folder; nothing new appears there and no build starts.

## Release notes
- `scripts/install.sh --help` prints its usage instead of installing into a folder named `--help`.

## Log
- 2026-11-10: written by the Leader from proposed/install-help-taken-as-folder.md after the owner's "Yes, in 0.5" (fix before v0.5.0-rc.1). Librarian references before dispatch.
- 2026-11-10: librarian batch a59f7d1 set wiki: and Must read. Dispatched to worker (worktree).
- 2026-11-10: worker submission 4ddd3a9; to the reviewer (round 1/3). A bare `-` is refused too; a folder starting with `-` is given as `./-name`.
  Wiki: must-read wiki/pages/development/packaging/install.md — a failed build leaves the old ctxm and creates no folder (TSK-116), so the option check had to come before both the build and the mkdir
  Wiki: read wiki/pages/development/scripts.md, wiki/pages/development/packaging/gotchas.md
  Wiki: updated wiki/pages/development/packaging/install.md (arguments are checked before the build, TSK-123)
  Wiki: saved ~3 min (packaging/install.md)
- 2026-11-10: review round 1/3 PASS (scripts/check.sh ok; --help/-h exit 0, unknown options exit 1, nothing built or created). Non-blocking: install.md:16 is 160 columns (librarian). Reviewer note for the librarian: agents/reviewer/install-script-options.md. Merged into main.
  Wiki: must-read wiki/pages/development/packaging/install.md — a failed build leaves the old ctxm and creates no folder (TSK-116), so I checked that the new option check exits before both `build_release` and `mkdir -p`
  Wiki: read wiki/guidelines.md, .claude/rules/clean-code.md
  Wiki: also used scripts/lib/common.sh (sourcing it creates nothing; `die` writes to stderr and exits 1)
  Wiki: saved ~3 min (packaging/install.md)
