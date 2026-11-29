---
covers: [crates/core/src/unapply/**]
reviewed: 2026-11-20
---
# Unapply: restoring one template of several, or every template

How the restore (`restore.md`) behaves when a project has several templates: taking one out re-plans the others as an
update; taking all out runs the single-file table on every file.

## One template of several (TSK-155)
Taking template B out of [A, B] (`several.md`) re-plans A as an update, so each file is one of two kinds:
- **Shared, still written by A:** the update's merge (`update/kept.rs`): base the stored `rendered`, ours the file on
  disk, theirs A rendered onto the stored base. B's part goes, the owner's edits elsewhere stay, the file now lists
  only A. An edit inside B's part, or **touching it** (the last line of the section before B's), is a clash: the
  file is planned `Modify` with conflict markers and recorded `conflicted`, as an update plans one. The Markdown
  restore that keeps a touching edit (`../../../formats/markdown/restore.md`) is not used here: the update's merge
  falls back to lines once B's heading is gone.
- **Only B wrote it:** given back by `restore.md`'s table (`unapply/given_back.rs` runs `unapply/file.rs`), recorded
  flag included, and shown as an update's file: `Restore`/`Remove` → `Drop`, `Unchanged` → `Unchanged`, `Keep(_)` →
  `Keep`, never `conflicted`. Nothing is held (REQ-009 §6.2, TSK-169: `given_back::release`): a **held** row is
  released with `Release::Keep`, so the file stays as the owner left it and B leaves the lock.

## Every template at once (TSK-168)
`UnapplyRequest::Everything` runs `restore.md`'s table on every file, shared or not: the stored `rendered` holds every
template's part, so one restore takes them all out. Unlike taking one out, an edit touching a section is kept by
the Markdown restore and an edit inside one is `Keep(Conflict)` (held, no markers), never a conflicted `Modify`.
A file the own layer writes is restored onto its original with the own part on it
(`../../ctxm-folder/own-layer-unapply.md`).
