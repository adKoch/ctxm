---
covers: [crates/core/src/update/**]
reviewed: 2026-10-12
---
# Planning an update

Built in TSK-015 (ADR-004, ADR-007, ADR-008, ADR-014). `plan_update(library, project, &UpdateRequest)` works out
everything an update to a newer pin does and writes nothing; the caller runs
`ProjectFiles::write_all(plan.write_plan())` after the review, as for an apply (`apply-plan.md`). Command:
`../../../cli/update-command.md`.

## Input
`UpdateRequest { template, source, commit, values, project }`, the fields of `ApplyRequest`. The library port is
opened at the new commit; the old one is not needed, as the stored `rendered` copy is the base. `values` override
the history's values and are kept in the new history (ADR-007). A project without a lock, or whose lock does not
list the template, is `UpdateError::NotApplied`; every other refusal is `UpdateError::Plan(ApplyError)`, the apply's.

## Theirs: the new render
Flatten, read, render and combine exactly as an apply (shared `apply::{fragments, targets}`), except what each
target is combined onto: a managed file's stored **base** (nothing when the apply created it), a new target's file
on disk. A template with no change therefore reproduces the stored `rendered` byte for byte, and nothing is merged.

## Per file
- **Managed, still in the template:** 3-way merge, base `rendered`, ours the file on disk, theirs the new render
  (`update/merge.rs`). Ours equal to base or theirs gives theirs; theirs equal to base keeps ours; otherwise the
  handler's `merge` (Markdown per section, TOML per key, line fallback; `../../formats/markdown/update.md`). Conflicts
  come back marked diff3 style (`<<<<<<< ours`, `||||||| original`, `=======`, `>>>>>>> theirs`, from `diffy`;
  shapes: `../../formats/conflict-markers.md`).
  Not UTF-8 on any side and changed on both: the user's bytes stay and the file is conflicted.
  A file the user deleted stays deleted; if the template changed it, it is conflicted (modify/delete).
  The new `rendered` copy is always the new render; the file is written only when its bytes or flag change.
  The executable flag is the file's or the new fragments' (an update never clears a bit, as an apply). The
  recorded original flag stays the first apply's (`original-flag.md`).
  `conflicted` stays set when it was (only `resolve` clears it).
- **New target:** planned as an apply (`Create`, `Modify`, `Unchanged`, `Skip`), base stored.
- **Dropped** (not in the template, or every fragment now skipped): unedited (disk equals `rendered`) means `Drop`:
  removed when the apply created it, restored to its base when it existed before (deleting a user's own file would
  lose it); it leaves the history and both stored copies go (`Release` in `../project-files.md`). Edited or deleted
  means `Keep`: left as it is, listed by `UpdatePlan::kept_files`, and still counted when it was conflicted. A `Keep`
  file that existed before the first apply stays in the history unchanged, copies included: its base is the only
  copy of the user's original (REQ-001 P1, ADR-004), which unapply restores. One the apply created is released.

## What the plan says
`UpdatedFile { path, change, merge_type, before, content, executable, conflicted, risks, warnings }`: an apply's
`PlannedFile` with `content` optional (absent after) and `conflicted`. `code_running_changes` counts `Create`,
`Modify` and `Drop` (a restored file) with a risk; `conflicted_files` gives the count for exit code 2. Files come
in template order, then dropped files in path order.

## Identifier
Hex SHA-256 with the apply's `Fingerprint` under its own tag (`ctxm update plan 1`): the request, the old lock text,
the values, every fragment, per file its path, the file on disk, the stored `rendered` and its combine base,
then the write plan. Bump the tag when the hashed fields change.

Tests: `crates/core/src/update/tests/` (two `MemoryStore` libraries as C1 and C2, a `MemoryProject` applied at C1
with `plan_apply`, then edited through `write_all`).
