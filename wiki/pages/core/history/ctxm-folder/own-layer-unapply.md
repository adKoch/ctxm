---
covers: [crates/core/src/unapply/own.rs, crates/core/src/unapply/error.rs]
reviewed: 2026-11-27
---
# The own layer when no template is left

What an unapply does with the own parts when it leaves no template (TSK-169; REQ-009 §2a.8); the layer: `own-layer.md`,
the defaults it reads: `own-layer-defaults.md`.

Unapplying every template (`Everything`, `Template` of the only one, or `File`/`TakeOriginal` of a template's last
file, as a held file is finished later) leaves the own parts in the files as plain text and nothing of ctxm
(REQ-009 §2a.8, the Leader's reading in TSK-169's Log), so a project with only its own layer never exists.
`unapply/own.rs` (`OwnParts`):
- The layer is read and rendered once, with the template defaults the lock kept (`own-layer-defaults.md`), the project's
  values and
  the caller's `ProjectBuiltins`: the library is not read. A part that cannot be rendered is
`UnapplyError::OwnPartUnrendered`: the render error naming the part `.ctxm/own/<target>` and the variables nothing fills
  (`RenderError::unfilled`), then the way out: `ctxm update` first, which needs every template in the library, so the
  advice says to bring back a missing one or point ctxm at the library that holds it (`ctxm config library <path>`, or
  `CTXM_LIBRARY`, which wins while it is set).
- A file marked `.` is restored onto `plain`, its original with the own part combined on it as an apply combines it
  (`targets::combine`; a file the apply created: the part alone), instead of the original
  (`../plans/unapply-plan/restore.md`). A conflict there holds a file with an original, and keeps one without
  (`CreatedAndEdited`). A file only the layer writes, unedited, is `Unchanged`.
- `leaving`: `compose_own_layer` with only the fragments of files still held, so `own.toml` and `own/` go with the
  lock, and a held file keeps its part for a later unapply. A project without a layer gets no change, so a 0.6
  plan's text stays as it was (`plain` is hashed only when present). Its identifier does not: for the same unapply
  of a project without a layer, a v0.6.0 build and the 0.8 builds give two identifiers, for a cause not traced here.
- `plan_unapply` reads the layer only when the request leaves no template (`UnapplyRequest::leaves_no_template`);
  `File` and `TakeOriginal` get `OwnParts::none()` unless that finishes the last held file. Empty `.ctxm/` folders are
  pruned by the filesystem adapter (`project-fs/src/folders.rs`), so a `MemoryProject` test with no `.ctxm/` path
  is enough for "`.ctxm/` is gone".


