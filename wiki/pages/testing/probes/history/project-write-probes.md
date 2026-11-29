---
covers: [crates/project-fs/**]
reviewed: 2026-10-12
---
# Probing the project files adapter

How `crates/project-fs` is tested (design: `../../../core/history/project-files/README.md`) and what a reviewer can
re-run.

- **Snapshot compare:** every failure test takes a snapshot of the whole temporary project (path, bytes, mode, link
  target, folders) before and after and asserts equality. That also proves no temporary `.ctxm-tmp` or `.ctxm-bak`
  file survives.
- **Failure injection:** a read-only file (refused up front), a read-only folder (the second change fails after the
  first was written), a folder where a file goes, and `ProjectDir::with_rename` with a closure that fails at the
  n-th rename (`failing_at(2)`), or from the n-th on (`failing_from(2)`, which also fails the rollback and gives
  `RollbackFailed`). A rename that fails only once leaves the rollback working.
- **Rollback pitfall:** with hard-link backups, `rename(backup, target)` is a no-op while both names are one file.
  The test "failing last rename" finds a stray backup if the restore forgets to delete it.
- **Symlink cases:** folder link outside, `.ctxm` link outside, `.ctxm -> .`, `docs -> .ctxm/base`, last component
  (`CLAUDE.md -> AGENTS.md`) for write, remove and read, a dangling link, a link to a file outside. Each asserts the
  named error, the unchanged project and an empty outside folder.
- **Modes:** run `cargo test` under umask 022, 002 and 077. The script test compares the executable with a plain file
  of the same run (`mode | (mode & 0o444) >> 2`); `0o640 -> 0o750` catches a forced `0o755` at any umask.
  Clearing (`tests/clearing.rs`, `FileChange::restore_plain`) checks several starting modes (`0o755`, `0o750`,
  `0o700`, `0o711`), so clearing only the owner's x or forcing `0o644` fails; a rollback is a snapshot compare.
- **Mutations** (each made one test fail, tried in a copy of the file with `sed` and restored): symlink check off, a
  folder accepted as last component, read-only check off, rollback skipped or not reporting, backup not removed
  (after a restore, after success), folders not removed on rollback, x not added, `0o755` forced, old bits not kept,
  cleaning outside `.ctxm/`, upfront and in-flight second-name checks off; for TSK-044: `Clear` keeping the mode,
  clearing only `0o100`, forcing `0o644`, `ExecuteBit::of` ignoring `clears_executable()`, `Keep` clearing, never
  removing `.ctxm` itself, the climb not stopping at the root, `remove_dir_all` in the climb. Not reachable on
  Linux: the symlink re-check in `Transaction::existing` (a race), the no-hard-link fallback of `back_up`.
- **Which file a failed rollback names:** with hard-link backups a step whose rename failed still has a `Restore`
  undo whose target is the untouched original. Plan `a.md` and `sub/b.md` with the rename failing from call 2 on
  (`failing_from(n)`), on the write path and on the removal path, and check the content of the named path against the
  snapshot, not only the `RollbackFailed` variant.
- **Folder climb:** `Path::new(".ctxm").ancestors()` ends with `""` and `root.join("")` is the root, so a climb of
  emptied folders starting at a file named `.ctxm` can reach `remove_dir(root)`; probe a plan removing that file.
