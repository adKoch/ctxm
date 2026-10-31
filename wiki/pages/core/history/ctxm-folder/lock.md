---
covers: [crates/core/src/history/**]
reviewed: 2026-10-31
---
# The lock

`.ctxm/ctxm.lock` as built in TSK-013 (`crates/core/src/history/`); the folder it lives in: `README.md`.

- `version = 4`, `folders` (those the apply created, only when any: `../created-folders.md`), then `[values]`,
  `[[templates]]` (`name`, `source`, `commit`) and `[[files]]` (`path`, `template`, `merge_type`, `executable`,
  `base`, `base_executable` only with a base, and `conflicted = true` only for a file an update left conflicted;
  TSK-015). Versions 1 (no `conflicted`), 2 (no `base_executable`) and 3 (no `folders`) are still read; a key in a
  version older than its own is refused as unreadable (code: `history/lock/`).
  Templates sort by name, files by path, values by name; `render_lock` and `parse_lock` convert, and reading back
  what was saved gives the same history. Unknown keys and other versions are refused: the version is read first, so
  a newer lock with extra keys is `UnsupportedVersion`, which names no line; other parse errors name the line and are
  printed escaped (a cloned lock is untrusted).
- `base = false` records that the apply created the file: no base copy is stored and unapply removes it. Copies
  live at `.ctxm/base/<path>` and `.ctxm/rendered/<path>` (`copy_path`).
- A committed lock is outside input, so reading checks it as `template.toml` is checked: canonical paths
  (`../../library/templates.md`), none inside `.ctxm/` (any letter case), known merge types, no duplicates, a listed
  template per file, source and commit printable ASCII.
- The executable flag is `ManagedFile.executable`, written to the file. The apply fills it from the library
  model's flag, `LibraryStore::is_executable(fragment)` (TSK-025; `../../library/README.md`); `FlatEntry` has none.
  `ManagedFile.base_executable` is the original's flag, recorded at the first apply and kept by updates; unapply
  restores it (TSK-040). `None` without a base or from an older lock (unknown); with `base = false` it is refused.
- `read_base` returns `None` only when `has_base` is false; a base the lock promises but `.ctxm/` lacks, or a
  missing `rendered` copy, is `HistoryError::MissingCopy` (so a lost copy never reads as "ctxm created the file").
- Files that differ only in letter case, or one that is the folder of another, are refused in the lock. The case
  folding is Unicode lowercase only, so `aσ`/`aς` or NFC/NFD `é` pass the lock; the adapter refuses changes that
  resolve to one file. The check is O(n log n), as a hostile lock may list 100k files.
- Project value names follow the template variable-name rule by the same check (`problem_with`): identifiers, none
  reserved (`project`, `true` ...). Others give `HistoryError::InvalidValue` on save and read, with the same
  `VariableProblem` text as template variables (`../../rendering/README.md`).
