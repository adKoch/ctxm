---
covers: [crates/core/src/unapply/file.rs, crates/core/src/unapply/after.rs, crates/core/src/unapply/restore.rs, crates/core/src/unapply/tests/**]
reviewed: 2026-11-18
---
# Unapply: the restore of one file

How `plan_unapply` restores each file: a 3-way merge of the stored copies, and what happens to the file and the history
in each situation. The request, the history after and the identifier: `README.md`.

The restore (`unapply/restore.rs`) is a 3-way merge: base the stored `rendered`, ours the file on disk, theirs the
stored **base**. Ours equal to rendered gives the base byte for byte. Markdown with both sides changed takes the
template's sections out section by section, keeping an edit next to them (`../../../formats/markdown/restore.md`);
other files use the update's `merge_file`, where such an edit conflicts (diff3 treats touching hunks as one). There
a `.json` file merges per key and array entry, which takes the template's keys and entries out and keeps the user's
next to them (`../../../formats/json/restore.md`).

| Situation | `UnapplyChange` | On disk | History |
|---|---|---|---|
| Existed before, merges cleanly | `Restore` | the merge | released |
| Merge equals the file on disk | `Unchanged` | as it is | released |
| Existed before, merge conflicts (also non-UTF-8 on both sides) | `Keep(Conflict)` | as it is, no markers | **held** |
| Existed before, user deleted it | `Keep(Deleted)` | stays deleted | **held** |
| Created by the apply, unedited | `Remove` | removed | released |
| Created by the apply, edited | `Keep(CreatedAndEdited)` | as it is | released |
| Created by the apply, deleted | `Unchanged` | stays deleted | released |

Released files leave the lock and both copies go (`Release` in `../../project-files/README.md`). A **held** file stays in the
history unchanged, copies included: its base is the only copy of the user's original (REQ-001 P1), and a later
unapply restores it once the user settles the file.

A restored file gets the original's recorded flag, even when only the flag differs, unless the user changed the flag
after the apply (`../original-flag.md`).

Taking one template out of several, or every template: `restore-several.md`.
