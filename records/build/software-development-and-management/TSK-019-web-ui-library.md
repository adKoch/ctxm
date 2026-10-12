---
id: TSK-019
title: "Web UI: browse, compose and preview templates"
status: proposed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-019-web-ui-library
depends_on: [TSK-017]
scope: [web/** (new), flake.nix and flake.lock (the Node toolchain), scripts/**, docs/**, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/README.md   # the UI page TSK-017 rewrites from the contract
  - wiki/pages/cli/output-and-exit-codes.md   # escaping of names and text the UI must show visibly
  - wiki/pages/core/library/joining.md   # compose by link or copy
  - wiki/pages/core/library/flattening.md   # what a preview shows
  - wiki/pages/core/library/templates.md   # template and fragment shapes to browse
  - wiki/pages/server/README.md   # the API the UI calls
  - wiki/pages/security/README.md   # code-running changes marked prominently
  - wiki/pages/cli/porcelain.md   # fixed words shared with the API
  - wiki/pages/development/scripts.md   # the UI build and check steps join the scripts
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002)
---
## Must read (provisional; the librarian revises it when the outline is written in full)

[worker, reviewer, tester]
- wiki/pages/web-ui/README.md   # the UI's scope and rules; the contract's UI summary
- wiki/pages/cli/output-and-exit-codes.md   # closest model: how names and text are escaped for display

[worker, reviewer]
- wiki/pages/core/library/joining.md   # compose by link or copy, what the user chooses

## Goal
(Outline; written in full when TSK-017's contract is reviewed.) A Svelte + CodeMirror web UI, built by the flake's
toolchain, lets the user browse the library, compose a template by link or copy, and preview it, showing paths and
names with visible whitespace and escaped invisible characters (TSK-010 review).

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 2, in parallel with TSK-018.
