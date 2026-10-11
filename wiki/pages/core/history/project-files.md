---
covers: [crates/core/src/history/**, crates/project-fs/**]
reviewed: 2026-10-12
---
# Project files port

Approved design (ADR-002, ADR-004, ADR-008); the core side is built (TSK-013, `crates/core/src/history/`), the file
system adapter is TSK-028 (its own crate, `crates/project-fs`). `ProjectFiles` gives the core a project's files and
its `.ctxm/` folder (`../../architecture/ports-and-adapters.md` has the signatures).

## What it does
- `read(path)` returns a `ProjectFile { bytes, executable }` or `None`. The history is not a special call: the lock
  and the copies are files at `.ctxm/ctxm.lock`, `.ctxm/base/<path>` and `.ctxm/rendered/<path>`, read by
  `load_history` and `read_copy` (`ctxm-folder.md`), so the adapter knows no TOML.
- `write_all(&WritePlan)` applies a plan of `FileChange`s (`Write { bytes, executable }` or `Remove`) **together**:
  every file changes, or none does. The adapter writes temporary files next to their targets, moves them into place,
  and if any step fails restores every file it touched, `.ctxm/` included (order and cleanup: model
  `../library/writing-copies.md`). A removed file that is already gone is not an error.
- `WritePlan::new` already refuses what needs no file system: a path that is not canonical (`check_relative`:
  absolute, `..`, `\`), a path listed twice, and a path that is both a file and a folder of another change.
- The adapter must also refuse, before its first write, **any path that passes through a symlink**, in the project or
  in `.ctxm/`, whether it leads outside or stays inside (`ProjectError::ThroughSymlink`; as `writing-copies.md`:
  nothing is written through a symlink). The last component counts too: a managed file that is itself a symlink
  (`CLAUDE.md -> AGENTS.md`) is never read through or replaced, so the user's link survives. A link like
  `.ctxm -> .` or `docs -> .ctxm/base` would hide history writes among project files or overwrite a stored base.
  It also refuses a folder where a file goes (`NotAFile`) and two
  changes that resolve to one file (case-folding file systems). `executable: true` sets the executable bit; `executable: false` never removes an
  existing one (a local `chmod +x` is a local edit), so `read` still reports `executable: true` after a library
  change to plain.
- A rollback decides "did this path exist before" with `symlink_metadata` (lstat), never `exists()`, which follows
  links: a dangling symlink looks missing, and removing what "we created" deletes the user's link. A rollback never
  removes a symlink (found in `library init`, TSK-027; probe: `../../testing/probes/cli-binary-probes.md`).
- If a step fails and the restore fails too, the error is `RollbackFailed { path, message }` and names a file left
  changed; otherwise `Failed`.
- `Remove` deletes the file, then the folders it empties inside `.ctxm/` only; folders of the project stay.
- An update keeps the stored base with `BaseCopy::Keep` (no read-back, no rewrite); `Store(bytes)` writes it and
  `None` means the apply created the file. `WritePlan::new` also refuses paths that collide ignoring case.
- `compose_save(history, applied files)` builds the plan for an apply: managed files (with the history's executable
  flag), `rendered` copies, `base` copies only where the history says `has_base`, and the lock. It refuses a file the
  history does not list or whose base disagrees with `has_base`; a managed file inside `.ctxm/` is refused too, since
  it could overwrite the history.
- Tests use `MemoryProject` (`history/tests/memory_files.rs`: snapshot, rollback, read-only and symlink injection);
  the adapter uses temporary project folders and injected failures. How the adapter works: `../../architecture/project-fs-adapter.md`.

## Rules
- **Rule (ADR-004):** a failed apply or update leaves the project as it was (temporary files, then move into place).
- **Rule (ADR-008):** a target path never leaves the project folder (no `..`, no absolute paths, no symlink escapes).
- **Rule (ADR-002):** the core knows no adapters.

Path probe shapes: `../../testing/library-path-probes.md`, `../../testing/probing-refusals.md`.
