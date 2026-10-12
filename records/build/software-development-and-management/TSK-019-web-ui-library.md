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
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002)
---
## Goal
(Outline; written in full when TSK-017's contract is reviewed.) A Svelte + CodeMirror web UI, built by the flake's
toolchain, lets the user browse the library, compose a template by link or copy, and preview it, showing paths and
names with visible whitespace and escaped invisible characters (TSK-010 review).

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 2, in parallel with TSK-018.
