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
- `is_folder(path)` (TSK-045): whether a folder is there (false for nothing; a file is `NotAFile`, a symlink
  `ThroughSymlink`), so an apply records the folders it creates (`created-folders.md`).
- `write_all(&WritePlan)` applies a plan of `FileChange`s (`Write { bytes, executable }` or `Remove`, plus
  `clears_executable()`, set only by `restore_plain`; the field is private, so the adapter compiles unchanged)
  **together**:
  every file changes, or none does. The adapter writes temporary files next to their targets, moves them into place,
  and if any step fails restores every file it touched, `.ctxm/` included (order and cleanup: model
  `../library/writing-copies.md`). A removed file that is already gone is not an error. After success it removes
  the plan's `empty_folders` that are empty (an unapply, `created-folders.md`).
- `WritePlan::new` already refuses what needs no file system: a path that is not canonical (`check_relative`:
  absolute, `..`, `\`), a path listed twice, and a path that is both a file and a folder of another change.
- What the adapter refuses (symlinks, folders, executable bit) and how it rolls back: `write-refusals.md`.
- An update keeps the stored base with `BaseCopy::Keep` (no read-back, no rewrite); `Store(bytes)` writes it and
  `None` means the apply created the file. `WritePlan::new` also refuses paths that collide ignoring case.
- `compose_save(history, applied files)` builds the plan for an apply: managed files (with the history's executable
  flag), `rendered` copies, `base` copies only where the history says `has_base`, and the lock. It refuses a file the
  history does not list or whose base disagrees with `has_base`; a managed file inside `.ctxm/` is refused too, since
  it could overwrite the history.
- `compose_update(history, &UpdatedFiles { written, untouched, released })` (TSK-015; `compose_save` is it with only
  `written`): `untouched` files get only a new `rendered` copy (the file on disk is not written, so a file the user
  deleted is not brought back); `released` files leave the history, both copies are removed, and the file goes as
  its `Release` says (`Remove`, `Restore { bytes, executable, exact_flag }` to its base, `Keep`). Only
  `exact_flag: true` with `executable: false` (an unapply, TSK-040) becomes `FileChange::restore_plain`, which
  clears an existing bit; an update's restore sets `exact_flag: false` and keeps the bit. A released file the history
  still lists, or an untouched one it does not, is `Inconsistent`.
- `compose_unapply(after, released, freed)` (TSK-034): the lock written as `after`, or removed when `after` is
  `None`, the released files as in an update (`plans/unapply-plan.md`), and the `freed` folders to remove when
  empty (TSK-045).
- Tests use `MemoryProject` (`history/tests/memory_files.rs`: snapshot, rollback, read-only and symlink injection);
  the adapter uses temporary project folders and injected failures (`../../architecture/project-fs-adapter.md`).

## Rules
- **Rule (ADR-004):** a failed apply or update leaves the project as it was (temporary files, then move into place).
- **Rule (ADR-008):** a target path never leaves the project folder (no `..`, no absolute paths, no symlink escapes).
- **Rule (ADR-002):** the core knows no adapters.

Path probe shapes: `write-refusals.md`.
