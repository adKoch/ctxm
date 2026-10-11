---
covers: [crates/**]
reviewed: 2026-10-11
---
# Architecture

Cross-cutting design of `ctxm`, a Rust workspace (ADR-002). Product areas have their own folders; this one says how
they fit together. Nothing is built yet: these pages describe the approved design.

| Item | What it covers |
|---|---|
| `workspace.md` | The crates, what each owns, what depends on what |
| `ports-and-adapters.md` | The two ports and their adapters |
| `project-fs-adapter.md` | The project files adapter: order of steps, rollback, modes, second names |
| `modes.md` | Local and hosted operation, where apply runs |
