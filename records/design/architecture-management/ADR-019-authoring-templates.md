---
id: ADR-019
title: Templates are authored in ctxm — one commit per save, own fragments under the template's folder
status: accepted
date: 2026-11-01
deciders: adam koc (owner)
extends: ADR-003 (library model), ADR-005 (storage), ADR-008 (code marks)
---
## Context
Until 0.4 a base template, one with its own fragment files, is written by hand in the library's git repository.
REQ-004 asks for creating and editing templates from scratch in the web UI and the CLI.

## Decision
1. **A template's own fragments live under `local/fragments/<template name>/`**, as copied fragments already do, so
   names never collide between templates. Hand-made templates that keep fragments elsewhere stay readable and
   editable. An edit leaves their files where they are.
2. **One save is one library commit.** A save holds the template's description, variables and entries, and each
   entry's fragment content. It is refused when the library moved since the page or command read it, or when the
   user has uncommitted work in a file the save would change. This works like the description save (TSK-070).
3. **An edit writes only what changed.** A fragment file that no entry of this template uses any more is removed in
   the same commit, but only when it is under the template's own folder and no other template uses it.
4. **Code marks before saving** (ADR-008 §2). A file whose target can run code is marked as such where it is
   written, in the editor and in the CLI's output, before the save. Examples: hooks or settings, `.mcp.json`, an
   executable file, `.envrc`, a script.
5. **The CLI writes only from files you name** (`ctxm template add <name> <file> …`). It never reads a project's
   files on its own.

## Consequences
- The core gains a pure planner for an authored template. The git adapter gains a third write next to `store_copy`
  and `store_description`.
- The API gains create and save operations under the same guards as the other writes.

## Owner's words
- "is it possible to create a template without any source templates to create a base template or am I using this
  process wrong?" and "yes, write it up for 0.4" (2026-11-01).
- REQ-004 approved: "approved", confirmed "Both" (2026-11-01). §3.3, fragments under the template's own folder, was
  proposed in the approved REQ.
