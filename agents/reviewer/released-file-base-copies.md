# Releasing a managed file: what happens to its base copy (TSK-015 review, 2026-10-11)

- When an update stops managing a file (the template dropped it), check every branch for the `.ctxm/base/<path>`
  copy: it is the user's file from before the first apply, the only copy ctxm has of it (REQ-001 P1: "the original
  is recoverable").
- Unedited + existed before: restoring the base to disk keeps the original (accepted by the Leader for TSK-015).
- Edited (or deleted) + existed before: in TSK-015 round 1 `release_changes` removed the base copy and left the file
  unmanaged, so the pre-apply original was gone from ctxm (only git could bring it back).
- A dropped file that was `conflicted` leaves the history with its markers still on disk: check it is still reported.
- Where to look: `crates/core/src/history/save.rs` `release_changes`, `crates/core/src/update/released.rs`.
- Resolved in TSK-015 round 2 (14beb2b): an edited/deleted dropped file with a base stays in the history unchanged
  (`Record::Held`), copies included; a `Keep` file still carries `conflicted` into the count. Later updates hold it
  again; once the user reverts it (disk equals `rendered`) it becomes `Drop` and goes back to its base.
