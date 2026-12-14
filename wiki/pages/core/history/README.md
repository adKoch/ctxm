---
covers: [crates/core/**, crates/project-fs/**]
reviewed: 2026-12-14
---
# Project history and updates

Approved design (ADR-004, ADR-008, ADR-014); model, lock and project files port built in `crates/core/src/history/`
(TSK-013); the apply plan in `crates/core/src/apply/` (TSK-014); the update plan in `crates/core/src/update/` (TSK-015);
the unapply plan in `crates/core/src/unapply/` (TSK-034); the draft in `crates/core/src/draft/` (TSK-157, TSK-160,
TSK-167); several templates per project: ADR-022, REQ-009; the commands that use them follow.

| Item | What it covers |
|---|---|
| `ctxm-folder/` | `.ctxm/`: lock, base, rendered, current; what the lock holds |
| `instances.md` | Structured `(template, presets)` identity, bare-name resolution, per-instance planning, and shared targets |
| `version-pins/` | Each template's pin: a version and its commit, or a commit; the lock's format 8, its checks, a moved release refused |
| `project-files/` | The `ProjectFiles` port: all-or-nothing writes, paths that stay inside the project (`README.md`); what a write refuses and how it rolls back (`write-refusals.md`); the folders an apply created (`created-folders.md`) |
| `plans/` | Planning an apply, an update, an unapply: what each plan holds and refuses |
| `update-and-unapply.md` | The 3-way update, resolve, unapply, dry runs, the review step |
| `registry.md` | Which projects use which template |
| `status-and-diff/` | `ctxm status` (file states); `local-diff.md`: `ctxm diff`, the local diff, how content is escaped |
| `resolve.md` | `ctxm resolve`: which conflict markers block it, what it writes, exit codes |
