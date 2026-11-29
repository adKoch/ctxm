---
covers: [crates/core/src/history/**, crates/core/src/update/**, crates/core/src/unapply/**, crates/project-fs/**]
reviewed: 2026-11-09
---
# History probes

Probe topics for the history: the lock, the project files adapter, update and unapply.

| Item | What it covers |
|---|---|
| `history-lock-probes.md` | Hostile locks, timing of checks over all files, questions for a write port, probing `plan_applying_to` |
| `project-write-probes.md` | The project files adapter: snapshots, injected failures, symlink cases, mutations |
| `update-probes.md` | Probing an update: files the template drops, their base copies |
| `unapply-probes.md` | Probing `unapply`: last file of a template, held files, snapshots around refused runs |
