---
id: ADR-008
title: Nothing reaches a project without local review; changes that can run code are marked; servers only propose
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
Managed files can run code: Claude Code hooks in `settings.json` run shell commands, `.mcp.json` starts processes,
scripts and `.envrc` run on use. A compromised hosted server or subscribed source could get code running on every
machine that applies from it. The owner wants web-UI conflict resolution "unless it's a really bad idea security
wise".

## Decision
1. **Local review step:** `apply` and `update` show the diff and ask for confirmation (or run with an explicit flag
   after a `--dry-run`).
2. **Code-running changes are marked** prominently in every diff: hooks, permissions, MCP servers, executable files,
   `.envrc`, scripts. Optional policy: never auto-accept them from subscriptions.
3. **Hosted mode (later):** a conflict resolved in the web UI is a *proposal*; the CLI pulls it, shows the diff and
   applies it after the user approves. No agent on a machine accepts writes from the server.
4. **Uploads** for web conflict resolution carry only managed files; a denylist (`.env`, `*.key`, …) and secret
   detection block uploads.
5. **Paths:** a target path never leaves the project folder (no `..`, no absolute paths, no symlink escapes).
6. Hosted server: HTTPS, authentication, revocable per-machine CLI tokens. Local server: binds to localhost.

## Consequences
- One extra confirmation per apply; `--dry-run` plus a flag keeps scripted use possible.

## Owner's words
- "We should allow that I think unless it's a really bad idea security wise" (2026-10-11)
- "server proposes is fine" (2026-10-11)
