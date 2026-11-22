---
covers: [crates/core/src/history/own/**, crates/core/src/unapply/own.rs, crates/core/src/history/lock/versions.rs]
reviewed: 2026-11-22
---
# The own layer once applied

What `.ctxm/own.toml` and `.ctxm/own/` hold after a draft is applied, and how plans read them (TSK-167; REQ-009 §2a.8;
ADR-022 §4); the plan that writes them: `draft-apply.md`.

- `.ctxm/own.toml` (`OWN_LAYER_PATH`): `version = 1`, then `[[own]]` (`target`, `merge_type` only when set,
  `render`), in the draft's order; the TOML entry is shared with `draft.toml` (`history/own/entry.rs`). Each
  content, byte for byte, at `.ctxm/own/<target>` (`own_layer_content_path`).
- `read_own_layer(files, &history)` (empty without `own.toml`) checks targets as the draft does (write-plan rules,
  none inside `.ctxm/`), merge types, the version (`OwnLayerUnreadable`). A listed content that is missing, or a
  file the lock marks `.` that the layer does not list (also with no `own.toml`), is `MissingCopy { copy: "own" }`:
  the own part is in no stored copy, so planning on would lose it. `compose_own_layer(files, own)` writes it, removes contents it no longer lists
  (case ignored, read leniently with `listed_targets`) and `own.toml` itself when `own` is empty.
- **Managed (REQ-009 §2a.8):** a file the layer writes lists `.` (`OWN_LAYER`) last in its lock `templates`
  (`lock.md`, format 6); a file only it writes lists `["."]`. Its copies are kept like any file's, so status reports
  it `unchanged` until edited.
- Every plan reads the layer (`plan_update`, `plan_added`, `plan_taken_out`), so an update keeps the own parts on
  top; `start_draft` starts with it, so an own part changes through a draft.

## When no template is left (TSK-169)
Unapplying every template (`Everything`, `Template` of the only one, or `File`/`TakeOriginal` of a template's last
file, as a held file is finished later) leaves the own parts in the files as plain text and nothing of ctxm
(REQ-009 §2a.8, the Leader's reading in TSK-169's Log), so a project with only its own layer never exists. `unapply/own.rs` (`OwnParts`):
- The layer is read and rendered once, with the template defaults the lock kept (below), the project's values and
  the caller's `ProjectBuiltins`: the library is not read. A part that cannot be rendered is
  `UnapplyError::OwnPartUnrendered`: the render error, then "run `ctxm update` first".
- A file marked `.` is restored onto `plain`, its original with the own part combined on it as an apply combines it
  (`targets::combine`; a file the apply created: the part alone), instead of the original
  (`../plans/unapply-plan/restore.md`). A conflict there holds a file with an original, and keeps one without
  (`CreatedAndEdited`). A file only the layer writes, unedited, is `Unchanged`.
- `leaving`: `compose_own_layer` with only the fragments of files still held, so `own.toml` and `own/` go with the
  lock, and a held file keeps its part for a later unapply. A project without a layer gets no change, so a 0.6
  plan and its identifier stay as they were (`plain` is hashed only when present).
- `plan_unapply` reads the layer only when the request leaves no template (`UnapplyRequest::leaves_no_template`);
  `File` and `TakeOriginal` get `OwnParts::none()` unless that finishes the last held file. Empty `.ctxm/` folders are
  pruned by the filesystem adapter (`project-fs/src/folders.rs`), so a `MemoryProject` test with no `.ctxm/` path
  is enough for "`.ctxm/` is gone".


## Extending (REQ-011 §3; the kept defaults: `own-layer-defaults.md`)
- Something else an unapply needs from the library: one more `History` field, set in `update/whole.rs`
  (`plan_files`) and read in `OwnParts::read`.
- A lock key: a `LockFile` field (skipped when empty), a row of `check_added_keys` and a version of `READ_VERSIONS`
  (`history/lock/versions.rs`), a test as in `history/tests/lock_defaults.rs`.
- Never: an unapply reading the library; defaults refreshed by the draft apply alone (an unapply would write an
  older default back); a default over a project value; anything kept without a rendered own part.
