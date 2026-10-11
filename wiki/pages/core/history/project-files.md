---
covers: [crates/core/**, crates/project-fs/**]
reviewed: 2026-10-11
---
# Project files port

Approved design (ADR-002, ADR-004, ADR-008); planned (TSK-013). `ProjectFiles` is the port that gives the core a
project's files and its `.ctxm/` folder (`../../architecture/ports-and-adapters.md`). The port trait lives with the
core; the real file system adapter is its own crate (`crates/project-fs`, package name chosen by the task).

## What it does
- Reads a managed file's bytes (or reports it absent) and reads and writes the history (`ctxm-folder.md`).
- Writes a plan's files, the history's copies and the lock **together**: every file changes, or none does. The
  adapter writes temporary files next to their targets, moves them into place, and if any step fails restores every
  file it touched, `.ctxm/` included.
- Refuses an unsafe target path with a named error before writing anything: absolute, containing `..`, or passing
  through a symlink that leads outside the project.
- The core is tested with an in-memory implementation; the adapter with temporary project folders and injected
  failures (a read-only file, a folder where a file goes).

## Rules
- **Rule (ADR-004):** a failed apply or update leaves the project as it was (temporary files, then move into place).
- **Rule (ADR-008):** a target path never leaves the project folder (no `..`, no absolute paths, no symlink escapes).
- **Rule (ADR-002):** the core knows no adapters.

Path probe shapes: `../../testing/library-path-probes.md`, `../../testing/probing-refusals.md`.
