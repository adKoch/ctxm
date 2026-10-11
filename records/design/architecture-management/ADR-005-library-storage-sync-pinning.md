---
id: ADR-005
title: The library is a git repository; offline first; pins are commits; remotes and subscriptions sync through git
status: accepted
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
The library must work offline, projects pin templates to commits, a hosted server is optional, and later the library
gains subscribed sections from remote sources with credentials.

## Decision
1. The library on each machine is a **git repository of plain files**. Every operation works offline against it.
2. A **pin** is `(source, commit)`. Projects change only through explicit operations (`update`).
3. The **hosted server** (later) is a git remote plus the web UI and API; sync is push/pull. Offline edits on two
   machines that conflict are handled like git: the push is rejected, then pull and merge (the same merge UI).
4. **Subscriptions** (later) are read-only remotes mounted under their own section, `sub/<name>/`, next to
   `local/`. Sync is fetch. To change subscribed content, copy it into `local/` (join by copy, ADR-003).
5. **Credentials** live in the OS keyring or environment variables, never in the library or in `.ctxm/`.

## Consequences
- History, diff and backup come from git for free.
- Release 0.1 needs only the local library; nothing in it blocks the hosted server or subscriptions.

## Owner's words
- "it must be able to work offline" (2026-10-11); "commit pinning should be fine I think" (2026-10-11)
- "we should also add (probably in the future) subscription, so that our library has sections of local or some
  subscribed sources, so that we can point to given url with credentials and sync with remote" (2026-10-11)
