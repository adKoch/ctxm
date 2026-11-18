---
covers: [crates/core/src/history/folders.rs, crates/core/src/history/plan.rs, crates/project-fs/src/folders.rs]
reviewed: 2026-10-12
---
# Folders ctxm created

Built in TSK-045 (DEF-002; REQ-001 §6 "unapply restores the original files"): after a full unapply the project is as
before the first apply, folders included. A folder the user had, or filled since, stays.

## Recorded
- `History.folders` (lock format version 4, top-level `folders = [...]`, written only when not empty;
  `ctxm-folder/lock.md`): the project folders an apply or update created for its files, never one inside `.ctxm/`.
- `missing_folders(project, created_paths)` asks the port's `is_folder` (`project-files.md`) for each folder on the
  way to a file the write creates, outermost first; a missing folder means every folder below it is missing too.
  The apply records them for its `Create` targets (`apply/mod.rs`); the update adds those of its `Create` files to
  the ones it keeps (`update/whole.rs`). A folder that exists at planning time is the user's and is never recorded.
- Reading checks them like file paths (`validate.rs`): canonical, outside `.ctxm/`, listed once, none a managed
  file path. A version 1 to 3 lock has none; `folders` in one of them is refused as unreadable.

## Removed
- `freed_folders(before, after)` (`unapply/plan.rs` calls it): the recorded folders with no file of the history
  after go out of the record and into `compose_unapply`'s third argument; with no history left, all of them.
- `WritePlan::removing_empty_folders(folders)` checks the paths and keeps them deepest first (`empty_folders()`),
  so `.claude/hooks` goes before `.claude`. The adapter removes each only after every change succeeded and the
  backups are gone, with `remove_dir` (which refuses a folder with content) and only when every component is a
  real folder, so no symlink leads it outside the project. A failure there is ignored: the files are written.
  A failed plan rolls back and removes no folder (`../../architecture/project-fs-adapter.md`).
- Only a full or file unapply removes folders; an update that drops a file leaves its folder and keeps it recorded,
  so the unapply still removes it.

## Older histories
A lock of version 3 or older records no folder: its unapply leaves every folder, as before TSK-045. The next apply
or update writes version 4, and only folders created from then on are recorded.

## Tests
`history/tests/folders.rs` (record, refusals, versions), `unapply/tests/folders.rs` (`MemoryProject` keeps folders
like a disk, `with_folder` adds an empty one of the user's), `project-fs/src/tests/empty_folders.rs`, e2e
`tests/e2e/tests/cli_unapply_folders.rs` and the journey test.
