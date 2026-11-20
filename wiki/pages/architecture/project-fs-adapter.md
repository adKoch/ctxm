---
covers: [crates/project-fs/**]
reviewed: 2026-10-12
---
# The project files adapter as built

TSK-028, `crates/project-fs` (package `ctxm-project-fs`), `ProjectDir::new(root)`. It implements the core's
`ProjectFiles` (contract: `../core/history/project-files/README.md`) with std only.

- **Order:** `validate` first (walk every path with one `lstat` per component: a symlink anywhere or at the end gives
  `ThroughSymlink`, a folder or file in the wrong place `NotAFile`; a read-only existing file gives `Failed`; two
  names with one `(device, inode)` give `DuplicatePath`), then change by change: stage `.<name>.ctxm-tmp-<pid>-<n>`
  beside the target (`create_new`, `sync_all`), keep the old content as a hard link `.<name>.ctxm-bak-...` (a rename
  where hard links fail), `rename` the staged file over the target. A failure rolls back newest first and removes
  the folders it made; success deletes the backups, then the folders a `Remove` emptied inside `.ctxm/`, `.ctxm`
  itself included (TSK-044): a plan that removes the lock and every copy leaves nothing of ctxm. The climb stops at
  the first folder with content and never reaches the project root. Then the plan's `empty_folders` go, each only
  when empty and reached through real folders (`remove_if_empty`, TSK-045, `../core/history/project-files/created-folders.md`).
  Both run only after success, so a rollback finds every folder as it was. `is_folder` walks like `read`.
- **Read-only files are refused**, not replaced: a rename would get past the user's protection silently.
- **Errors of `read`** say read: a failed `fs::read` is `ReadFailed` (`error::unreadable`), a failed `lstat` of
  the shared walk too (`error::as_read`); refusals (a symlink, a folder) stay. `chmod 000` shows it.
- **Rollback:** renaming a backup onto its own hard link does nothing and leaves both names, so the restore removes
  the backup afterwards. Only a regular file the transaction placed is deleted; a link is never removed. When the
  rename into place or a removal fails and the target is still there (the backup is its hard link), the step's backup
  is dropped (`drop_unneeded_backup`): nothing changed, so `RollbackFailed` must not name that file.
- **Modes:** a replaced file keeps the old file's permission bits; `executable` adds x wherever r is set (umask kept);
  `executable: false` never strips an existing x (a change of content is not a chmod), except a change whose
  `FileChange::clears_executable()` is true (an unapply restoring a plain original; TSK-040, TSK-044): it removes
  every x and keeps the other bits (`0o750` → `0o640`). `mode::ExecuteBit` (`Add`, `Keep`, `Clear`) carries the
  choice from the change to `apply_mode`. A rollback needs nothing extra: the backup is the old inode, bits
  included. Not unix: no executable bit.
- **Second names:** the upfront check sees existing files (hard links too, which are refused as duplicates); the
  in-flight check sees a new file that appeared under a second name (NFC/NFD on APFS). Linux tests simulate it with
  an injected rename that hard-links the first file.
- The rename is a field of `ProjectDir` so that tests can inject a failing step (`with_rename`, test-only).
  Probes: `../testing/probes/history/project-write-probes.md`.
- Tests that need a name the transaction takes build it with `stage::sibling` and put a file at **every** serial a
  plan can use, never one hard-coded serial: the order of `next_sibling` calls may change. Linux cannot make
  `remove_file` fail after the hard link succeeded in the same folder; `rollback.rs` gets there with an injected
  rename that, in a read-only folder, hard-links instead of moving (the fallback backup), so the removal then fails.
