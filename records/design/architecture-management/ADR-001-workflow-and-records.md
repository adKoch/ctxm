---
id: ADR-001
title: The Leader workflow, ITIL 5 records, a librarian-kept wiki and scripts, adopted from gamedev playground
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
The owner runs other projects with the workflow of `~/projects/gamedev/playground` and asked to "copy ideas from
gamedev/playground in case of claude workflow". This project is a solo Rust tool in its design phase, so the
playground's process is scaled down.

## Decision
1. **Roles.** The main session is the Leader (CLAUDE.md): plans, records and dispatches, never writes code. Subagents
   `worker`, `reviewer`, `tester`, `librarian` (`.claude/agents/`), with the playground's message formats, 3-round
   limits and the rule against stopping processes by name.
2. **Records** by ITIL 5 activity and practice (`records/README.md`), the same layout as the playground.
3. **Wiki** (`wiki/guidelines.md`): 600-word pages, 10-item folders, rule lines with their source; kept by the
   librarian from the start (seed, references, maintenance, release review batches).
4. **Commands** are `scripts/*.sh` inside a Nix flake dev shell; `scripts/check.sh` runs the minimal tier.
5. **Rules:** `.claude/rules/clean-code.md` and `.claude/rules/verification.md` (two tiers: minimal and full).
6. **Branches:** `main` plus `task/TSK-nnn-<slug>` per task; no release branches until there is a usable release.
7. **Golden vectors** for every merge and format handler change (`tests/vectors/<format>/`).
8. **Proposed corrections** inbox with the campground rule.
9. Deferred: the Planner session, timings, contract tasks (until the server API exists).

## Consequences
- Process overhead is front-loaded; the wiki is near-empty until the seed batch and the first tasks.
- The playground's files are the first real content for `ctxm` itself: once it can apply templates, this project's
  `.claude/` should be applied by `ctxm`.

## Owner's words
- "ITIL layout, scripts, first let's implement this workflow, but I'd like to already have librarian." (2026-10-11)
