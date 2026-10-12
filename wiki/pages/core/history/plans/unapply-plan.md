---
covers: [crates/core/src/unapply/**, crates/core/src/history/save.rs]
reviewed: 2026-10-12
---
# Planning an unapply

Built in TSK-034 (ADR-004, ADR-008, ADR-014; REQ-001 §6). `plan_unapply(project, UnapplyRequest)` works out what
removing a template does and writes nothing; the caller runs `ProjectFiles::write_all(plan.write_plan())` after the
review, as for an apply (`apply-plan.md`). No library is read: everything comes from `.ctxm/`. Command: TSK-036.

## Input and refusals
`UnapplyRequest::Template(name)` (every file of it, then the template) or `File(path)` (one managed file; its
template and the other files stay managed, as before). No lock or an unlisted template is
`UnapplyError::NotApplied`; a path the lock does not list is `NotManaged`. A selected file the lock marks
`conflicted` is `Conflicted(path)`, whose text points to `ctxm resolve <path>`; other files of the project can
still be unapplied one by one. A missing stored copy is `History(MissingCopy)`, so a lost base is never taken for
"the apply created it" and the user's file removed. An unreadable file (symlink, folder) is `Project`.

## Per file (`unapply/file.rs`)
The restore is the update's 3-way merge (`update::merge::merge_file`): base the stored `rendered`, ours the file on
disk, theirs the stored **base**. Ours equal to rendered gives the base byte for byte; otherwise the handler's
`merge` (`update-plan.md`). An edit on the line right next to the template's part conflicts (diff3 treats touching
hunks as one).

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

A restored file gets the original's recorded executable flag, even when only the flag differs; an older lock
leaves it unknown (`original-flag.md`).

## History after (`unapply/remaining.rs`)
Released files leave the history. A `Template` request also drops the template unless a held file still names it.
With no template left the plan's history is `None`: `compose_unapply(None, released)` removes the lock as well, so
nothing of `.ctxm/` is left (values included). The file-system adapter still keeps an empty `.ctxm/` folder
(it never removes `.ctxm` itself; a proposed correction from TSK-034).

## What the plan says
`UnappliedFile { path, change, merge_type, before, executable_before, content, executable, original_flag, risks }`:
an apply's `PlannedFile` without warnings (an unapply renders nothing). `code_running_changes` counts `Restore` files with a risk; `kept_files`
lists `Keep` files. Files come in path order.

## Identifier
Hex SHA-256 with the apply's `Fingerprint` under its own tag (`ctxm unapply plan 2`): the request kind and name, the
lock text before, per file its path, the file on disk, the stored `rendered` and base and the base's flag, then the
write plan.

Tests: `crates/core/src/unapply/tests/` (a `MemoryProject` applied with `plan_apply` from a `MemoryStore`, then
edited through `write_all`).
