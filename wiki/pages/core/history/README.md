---
covers: [crates/core/**, crates/project-fs/**]
reviewed: 2026-10-11
---
# Project history and updates

Approved design (ADR-004, ADR-008, ADR-014); planned (TSK-013 builds the history model, the lock and the project
files port; the commands that use it follow).

| Item | What it covers |
|---|---|
| `ctxm-folder.md` | `.ctxm/`: lock, base, rendered, current; what the lock holds |
| `project-files.md` | The `ProjectFiles` port: all-or-nothing writes, paths that stay inside the project |
| `update-and-unapply.md` | The 3-way update, resolve, unapply, dry runs, the review step |
& | Which projects use which template |
