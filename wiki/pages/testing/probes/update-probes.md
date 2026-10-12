---
covers: [crates/core/src/update/**, crates/core/src/history/save.rs]
reviewed: 2026-10-11
---
# Probing an update

From the TSK-015 review. How the update plan treats files it stops managing: `../../core/history/plans/update-plan.md`.

- **A file the template drops:** check every branch for its `.ctxm/base/<path>` copy. It is the user's file from
  before the first apply and the only copy ctxm has (REQ-001 P1: the original is recoverable).
- Unedited and existed before: the base is restored to disk, which keeps the original.
- Edited or deleted and existed before: the file stays in the history unchanged, copies included (`Record::Held`).
  Round 1 removed the base copy and left the file unmanaged, so the original was gone from ctxm.
- A dropped file that was `conflicted` leaves its markers on disk: check it is still reported (`Keep` carries the
  flag into the count).
- Later updates hold the file again; once the user reverts it (disk equals `rendered`) it becomes `Drop` and goes
  back to its base.
- Where to look: `release_changes` in `history/save.rs`, `update/released.rs`.
