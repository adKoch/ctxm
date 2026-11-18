---
covers: [crates/core/src/unapply/file.rs, crates/core/src/unapply/restore.rs, crates/core/src/unapply/tests/**]
reviewed: 2026-11-18
---
# Unapply: the restore of one file

How `plan_unapply` restores each file: a 3-way merge of the stored copies, and what happens to the file and the history
in each situation. The request, the history after and the identifier: `unapply-plan/README.md`.

The restore (`unapply/restore.rs`) is a 3-way merge: base the stored `rendered`, ours the file on disk, theirs the
stored **base**. Ours equal to rendered gives the base byte for byte. Markdown with both sides changed takes the
template's sections out section by section, keeping an edit next to them (`../../formats/markdown/restore.md`);
other files use the update's `merge_file`, where such an edit conflicts (diff3 treats touching hunks as one). There
a `.json` file merges per key and array entry, which takes the template's keys and entries out and keeps the user's
next to them (`../../formats/json/restore.md`).

| Situation | `UnapplyChange` | On disk | History |
|---|---|---|---|
| Existed before, merges cleanly | `Restore` | the merge | released |
| Merge equals the file on disk | `Unchanged` | as it is | released |
| Existed before, merge conflicts (also non-UTF-8 on both sides) | `Keep(Conflict)` | as it is, no markers | **held** |
| Existed before, user deleted it | `Keep(Deleted)` | stays deleted | **held** |
| Created by the apply, unedited | `Remove` | removed | released |
| Created by the apply, edited | `Keep(CreatedAndEdited)` | as it is | released |
| Created by the apply, deleted | `Unchanged` | stays deleted | released |

Released files leave the lock and both copies go (`Release` in `../project-files.md`). A **held** file stays in the
history unchanged, copies included: its base is the only copy of the user's original (REQ-001 P1), and a later
unapply restores it once the user settles the file.

A restored file gets the original's recorded flag, even when only the flag differs, unless the user changed the flag
after the apply (`original-flag.md`).

## One template of several (TSK-155)
Taking template B out of [A, B] (`unapply-plan/several.md`) re-plans A as an update, so each file is one of two kinds:
- **Shared, still written by A:** the update's merge (`update/kept.rs`): base the stored `rendered`, ours the file on
  disk, theirs A rendered onto the stored base. B's part goes, the owner's edits elsewhere stay, the file now lists
  only A. An edit inside B's part, or **touching it** (the last line of the section before B's), is a clash: the
  file is planned `Modify` with conflict markers and recorded `conflicted`, as an update plans one. The Markdown
  restore that keeps a touching edit (`../../formats/markdown/restore.md`) is not used here: the update's merge
  falls back to lines once B's heading is gone.
- **Only B wrote it:** given back by this page's table (`unapply/given_back.rs` runs `unapply/file.rs`), recorded
  flag included, and shown as an update's file: `Restore`/`Remove` → `Drop`, `Unchanged` → `Unchanged`, `Keep(_)` →
  `Keep`, never `conflicted`. Nothing is held (REQ-009 §6.2, TSK-169: `given_back::release`): a **held** row is
  released with `Release::Keep`, so the file stays as the owner left it and B leaves the lock.

## Every template at once (TSK-168)
`UnapplyRequest::Everything` runs this page's table on every file, shared or not: the stored `rendered` holds every
template's part, so one restore takes them all out. Unlike taking one out, an edit touching a section is kept by
the Markdown restore and an edit inside one is `Keep(Conflict)` (held, no markers), never a conflicted `Modify`.
A file the own layer writes is restored onto its original with the own part on it (`../ctxm-folder/own-layer.md`).
