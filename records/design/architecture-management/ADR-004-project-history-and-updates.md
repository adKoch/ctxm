---
id: ADR-004
title: Per-project history in .ctxm/ (base, rendered, current) and 3-way updates
status: proposed
date: 2026-10-11
deciders: adam koc (owner)
---
## Context
The owner wants to know "what original was, how it ended up after appending and whether there were some additional
changes afterwards", with "git-like logic"; edits in a project stay local; the history lives in the project.

## Decision
1. Each project has a **`.ctxm/`** folder: `ctxm.lock` (applied templates with their pinned `(source, commit)`,
   variable values, managed files) and, per managed file, stored copies of its **`base`** (the file before the first
   apply; may be absent) and **`rendered`** (the output of the last apply). **`current`** is the file on disk.
2. **Local edits** are `diff(rendered, current)`. They stay in the project.
3. **Update:** re-render from the new pin, then a 3-way merge with `rendered` as base, `current` as ours and the new
   render as theirs. Text uses a line-based 3-way merge (`git merge-file` semantics); Markdown and TOML merge per
   section and key first. Conflicts are marked and reported, never resolved silently; `resolve` marks them done.
4. **Unapply** restores `base`, keeping local edits where they merge cleanly, and reports the rest.
5. A failed apply or update leaves the project as it was (write to temporary files, then move into place).
6. Committing `.ctxm/` or ignoring it is the **user's choice** per project; the tool works either way (a fresh clone
   without `.ctxm/` treats the files as unmanaged).
7. The library keeps a **registry** (project paths per template) only so `update --all` can reach projects; it holds
   no history. A missing project is flagged, not an error.
8. `update` and `update --all` support `--dry-run`; `update --all` stops at each conflict and warns about projects with
   uncommitted changes.

## Consequences
- No embedded git repository inside projects; two stored copies per file are enough for the 3-way merge.
- `.ctxm/` doubles the disk use of managed files (small text files).

## Owner's words
- "we need some sort of memory system so that we know what original was, how it ended up after appending and whether
  there were some additional changes afterwards. It sounds like a subsystem with git-like logic." (2026-10-10)
- "Edits in the project should be local." (2026-10-10); history: "local sounds good" (2026-10-10)
- `.ctxm/` committed or not: "User decides I guess, either makes sense I think." (2026-10-11)
