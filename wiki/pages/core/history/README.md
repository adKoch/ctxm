---
covers: [crates/core/**, crates/project-fs/**]
reviewed: 2026-11-18
---
# Project history and updates

Approved design (ADR-004, ADR-008, ADR-014); model, lock and project files port built in `crates/core/src/history/`
(TSK-013); the apply plan in `crates/core/src/apply/` (TSK-014); the update plan in `crates/core/src/update/`
(TSK-015); the unapply plan in `crates/core/src/unapply/` (TSK-034); the draft in `crates/core/src/draft/` (TSK-157, TSK-160, TSK-167); several templates per project: ADR-022, REQ-009;
the commands that use them follow.

| Item | What it covers |
|---|---|
| `ctxm-folder/` | `.ctxm/`: lock, base, rendered, current; what the lock holds |
| `project-files.md` | The `ProjectFiles` port: all-or-nothing writes, paths that stay inside the project |
| `write-refusals.md` | What a write refuses (symlinks, folders) and how it rolls back |
| `created-folders.md` | The folders an apply created: recorded in the lock, removed by an unapply once empty |
| `plans/` | Planning an apply, an update, an unapply: what each plan holds and refuses |
| `update-and-unapply.md` | The 3-way update, resolve, unapply, dry runs, the review step |
| `registry.md` | Which projects use which template |
| `status-and-diff/` | `ctxm status` (file states); `local-diff.md`: `ctxm diff`, the local diff, how content is escaped |
| `resolve.md` | `ctxm resolve`: which conflict markers block it, what it writes, exit codes |
