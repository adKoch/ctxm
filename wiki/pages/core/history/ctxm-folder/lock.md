---
covers: [crates/core/src/history/**]
reviewed: 2026-12-13
---
# The lock

`.ctxm/ctxm.lock` as built in TSK-013 (`crates/core/src/history/`); the folder it lives in: `README.md`.

- `version = 9`, `ctxm_version` (from `env!("CARGO_PKG_VERSION")`), `folders` (those the apply created, only when any:
  `../project-files/created-folders.md`), then `[values]`, `[defaults]` (only when any, `own-layer-defaults.md`),
  `[[templates]]` (`name`, `source`, `version` only for a version pin, `commit`, `presets` when non-empty, and
  instance-scoped `values` when non-empty: `../version-pins/README.md`, `../instances.md`) and `[[files]]` (`path`,
  `templates` carrying canonical instance labels, `merge_type`, `executable`, `base`, `base_executable` only with a
  base, and `conflicted = true` only for a file an update left conflicted; TSK-015). Versions 1 (no `conflicted`), 2
  (no `base_executable`), 3 (no `folders`), 4 and 5 (no own layer), 6 (no `[defaults]`), 7 (no template `version`), and
  8 (no `ctxm_version`, `presets`, or `[[templates]].values`) are still read; a key in a version older than its own is
  refused (`NeedsVersion`; code: `history/lock/`). The next save writes version 9.
- Version 6 (TSK-167): a file lists the own layer's mark `.` (`OWN_LAYER`) last in `templates`; before a template it
  is `Inconsistent`. The layer itself is in `own.toml` (`draft-apply.md`).
- `templates` (version 5, TSK-152, ADR-022 §3) lists every template a file belongs to, in the order they were
  applied: `ManagedFile.templates`, kept in that order (not sorted), `belongs_to(name)` asks for one. Versions 1-4
  have one `template` per file, read as a list of one; `template` from version 5 or `templates` before it is refused.
  A file with no template is `HistoryError::NoTemplate`, one naming a template the project lacks `UnknownTemplate`
  (both name the file; the second also the template), one listing a template twice `Inconsistent`.
  The server's status and the porcelain `file` record show `first_template()`. A lock with files but no
  `[[templates]]` counts as unmanaged for apply, update and unapply (`draft-apply.md`).
  `[[templates]]` keep the order they were added (never sorted: it is the flattening order, REQ-009 §2.1; TSK-165);
  files sort by path, values by name; `render_lock` and `parse_lock` convert, and reading back
  what was saved gives the same history. Unknown keys and other versions are refused: the version is read first, so
  a newer lock with extra keys is `UnsupportedVersion`, which names no line; other parse errors name the line and are
  printed escaped (a cloned lock is untrusted).
The checks on a committed lock, the executable flags and the copies: `lock-checks.md`.
