---
covers: [crates/core/src/update/**]
reviewed: 2026-11-28
---
# Planning an update

Built in TSK-015 (ADR-004, ADR-007, ADR-008, ADR-014), for every template of a project together since TSK-153
(`whole.md`). `plan_update(library, project, &UpdateRequest)` works out what an update to newer pins
does and writes nothing (`pins.md`); the caller runs `ProjectFiles::write_all(plan.write_plan())` after the review, as for an
apply (`../apply/README.md`). Command: `../../../../cli/update-command/README.md`.

## Input
`UpdateRequest { template, source, commit, values, project }`, the fields of `ApplyRequest`. The library port is
opened at `commit`; the old one is not needed (the stored `rendered` copy is the base). `values` override
the history's values and are kept (ADR-007). A project without a lock, or whose lock does not
list the template, is `UpdateError::NotApplied`; pin refusals: `pins.md`; any other is `UpdateError::Plan(ApplyError)`, the apply's.
Every template of the project moves (`whole.md`).

## Theirs: the new render
Flatten the project's templates as one whole, read, render and combine exactly as an apply (shared
`apply::{fragments, targets}`), except what each target is combined onto: a managed file's stored **base** (nothing
when the apply created it), a new target's file on disk. A whole with no change therefore reproduces the stored
`rendered` byte for byte, and nothing is merged.

## Per file
- **Managed, still in the whole:** 3-way merge, base `rendered`, ours the file on disk, theirs the new render
  (`update/merge.rs`). Ours equal to base or theirs gives theirs; theirs equal to base keeps ours; otherwise the
  handler's `merge` (Markdown per section, TOML and JSON per key, line fallback; `../../../formats/markdown/update.md`,
  `../../formats/json/update/`). Conflicts come back marked diff3 style (`<<<<<<< ours`, `||||||| original`,
  `=======`, `>>>>>>> theirs`, from `diffy`; shapes: `../../../formats/line-merge/conflict-markers.md`).
  Not UTF-8 on any side and changed on both: the user's bytes stay and the file is conflicted.
  A file the user deleted stays deleted; if the whole changed it, it is conflicted (modify/delete).
  The new `rendered` copy is always the new render; the file is written only when its bytes or flag change.
  The executable flag is the file's or the new fragments' (an update never clears a bit, as an apply). The
  recorded original flag stays the first apply's (`../original-flag.md`).
  `conflicted` stays set when it was (only `resolve` clears it).
- **New target:** planned as an apply (`Create`, `Modify`, `Unchanged`, `Skip`), base stored.
- **Dropped** (no template writes it any more, or every fragment now skipped): `Drop` when unedited, `Keep` when
  edited or deleted; what each does to the file and the history: `dropped-files.md`.

## What the plan says
`UpdatedFile { path, change, merge_type, before, content, executable, conflicted, risks, warnings }`: an apply's
`PlannedFile` with `content` optional (absent after) and `conflicted`. `code_running_changes` counts `Create`,
`Modify` and `Drop` (a restored file) with a risk; `conflicted_files` gives the count for exit code 2. Files come
in the whole's order, then dropped files in path order.

## Identifier
Hex SHA-256 with the apply's `Fingerprint` under its own tag (`ctxm update plan 2`; 1 was 0.6's): the request,
the old lock text, the values, every fragment, per file its path, the file on disk, the stored `rendered` and its
combine base, then the write plan. Bump the tag when the hashed fields change.

Tests: `crates/core/src/update/tests/` (two `MemoryStore` libraries as C1 and C2, a `MemoryProject` applied at C1
with `plan_apply`, then edited through `write_all`; two templates: `whole.md`).

## Pages here
| Item | What it covers |
|---|---|
| `whole.md` | Every template of a project updated as one whole |
| `pins.md` | Which pin each template moves to, one template alone, a downgrade |
| `adding-and-own-layer.md` | A template added later, the own layer, a draft |
| `dropped-files.md` | Files an update drops |
