---
id: ADR-016
title: Unapply gives the original back in full — Markdown section by section, the executable flag, and on demand
status: accepted
date: 2026-10-12
deciders: adam koc (owner)
---
## Context
The TSK-034 review found two limits of the unapply plan: a Markdown file always falls back to the line merge, so a
user edit next to the template's appended section is reported as a conflict and the file is left for the user; and
the original executable flag is not stored, so a file the template made executable stays executable. The owner asked
whether a file unapply could not give back can be retried later (yes: it stays managed with its original stored, and a
later unapply restores it once the file is settled), and the Leader offered a way to take the original explicitly.

## Decision
1. **Markdown unapply works section by section:** the template's sections are taken out and the user's edits around
   them are kept, also when they touch the template's part (a handler change, with golden vectors).
2. **The original executable flag is recorded** in the history for files that existed before the first apply, and
   unapply restores it (a lock change; older locks still read).
3. **`ctxm unapply --take-original <file>`** writes the stored original back as it was, discarding the user's edits to
   that file after the review step; the user can see the original before deciding.

## Consequences
- Two core tasks (flag, Markdown restore) before the `unapply` command, which gains `--take-original` and a way to
  show the stored original.

## Owner's words
- On the executable flag: "YEs, unless its a big challenge" (2026-10-12).
- On retrying: "Can it rollback if unsuccesfully removed part is later on?" (2026-10-12).
- On the Markdown restore and `--take-original`: "yes to both, add --take-original too" (2026-10-12).
