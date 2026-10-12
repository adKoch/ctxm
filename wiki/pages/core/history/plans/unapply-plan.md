---
covers: [crates/core/src/unapply/**, crates/core/src/history/save.rs]
reviewed: 2026-10-12
---
# Planning an unapply

Built in TSK-034 (ADR-004, ADR-008, ADR-014; REQ-001 §6). `plan_unapply(project, UnapplyRequest)` works out what
removing a template does and writes nothing; the caller runs `ProjectFiles::write_all(plan.write_plan())` after the
review, as for an apply (`apply-plan.md`). No library is read: everything comes from `.ctxm/`. Command:
`../../../cli/unapply-command.md`.

## Input and refusals
`UnapplyRequest::Template(name)` (every file of it, then the template), `File(path)` (one managed file; the rest
stays managed) or `TakeOriginal(path)` (TSK-036, `unapply/original.rs`: that file's base byte for byte with the
recorded flag, edits discarded, `Restore` or `Unchanged`, released; a file without base is `NoOriginal`). No lock or
an unlisted template is `UnapplyError::NotApplied`; an unlisted path `NotManaged`. A
selected file marked `conflicted` is `Conflicted(path)`, pointing to `ctxm resolve <path>`; other files can still be
unapplied one by one. A missing stored copy is `History(MissingCopy)`, so a lost base is never taken for "the apply
created it". An unreadable file (symlink, folder) is `Project`.

## Per file (`unapply/file.rs`)
The restore (`unapply/restore.rs`) is a 3-way merge: base the stored `rendered`, ours the file on disk, theirs the
stored **base**. Ours equal to rendered gives the base byte for byte. Markdown with both sides changed takes the
template's sections out section by section, keeping an edit next to them (`../../formats/markdown/restore.md`);
other files use the update's `merge_file`, where such an edit conflicts (diff3 treats touching hunks as one).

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
unapply restores it once the user settles the file. `KeptReason` has a `Display` for the report.

A restored file gets the original's recorded flag, even when only the flag differs, unless the user changed the flag
after the apply (`original-flag.md`).

## History after (`unapply/remaining.rs`)
Released files leave the history. A `Template` request also drops the template unless a held file still names it.
With no template left the plan's history is `None`: `compose_unapply(None, released)` removes the lock as well, so
nothing of `.ctxm/` is left (values included); the file-system adapter then removes the emptied `.ctxm/` folder
as well (TSK-044).

## What the plan says
`UnappliedFile { path, change, merge_type, before, executable_before, content, executable, original_flag, risks }`:
an apply's `PlannedFile` without warnings. `code_running_changes` counts `Restore` files with a risk; `kept_files`
lists `Keep` files. Files come in path order.

## Identifier
Hex SHA-256 with the apply's `Fingerprint` under its own tag (`ctxm unapply plan 2`): the request kind and name, the
lock text before, per file its path, the file on disk, the stored `rendered` and base and the base's flag, then the
write plan. `take-original` is a kind of its own, so the tag stayed: older requests hash as before.

Tests: `crates/core/src/unapply/tests/` (a `MemoryProject` applied with `plan_apply` from a `MemoryStore`, then
edited through `write_all`).
