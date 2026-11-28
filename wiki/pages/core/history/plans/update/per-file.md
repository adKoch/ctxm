---
covers: [crates/core/src/update/merge.rs, crates/core/src/update/files.rs, crates/core/src/update/new_target.rs]
reviewed: 2026-11-28
---
# What an update does to each file

An update decides each managed file, new target and dropped file of the whole one by one (`README.md` has the
whole's steps).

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

