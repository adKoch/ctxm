---
covers: [crates/core/**, crates/project-fs/**]
reviewed: 2026-10-11
---
# Project history and updates

Approved design (ADR-004, ADR-008, ADR-014); model, lock and project files port built in `crates/core/src/history/`
(TSK-013); the apply plan in `crates/core/src/apply/` (TSK-014); the update plan in `crates/core/src/update/`
(TSK-015); the unapply plan in `crates/core/src/unapply/` (TSK-034); the commands that use them follow.

| Item | What it covers |
|---|---|
| `ctxm-folder.md` | `.ctxm/`: lock, base, rendered, current; what the lock holds |
| `project-files.md` | The `ProjectFiles` port: all-or-nothing writes, paths that stay inside the project |
| `write-refusals.md` | What a write refuses (symlinks, folders) and how it rolls back |
| `apply-plan.md` | Planning an apply: combined content, history, write plan, code-running marks, plan identifier |
| `update-plan.md` | Planning an update: new render, 3-way merge per file, conflicts, dropped files, identifier |
| `unapply-plan.md` | Planning an unapply: restore merge per file, held originals, history after, identifier |
| `update-and-unapply.md` | The 3-way update, resolve, unapply, dry runs, the review step |
| `registry.md` | Which projects use which template |
| `status-and-diff.md` | `ctxm status` and `ctxm diff`: file states, the local diff, how content is escaped |
| `resolve.md` | `ctxm resolve`: which conflict markers block it, what it writes, exit codes |
