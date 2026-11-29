---
covers: [crates/core/src/history/**]
reviewed: 2026-11-27
---
# The lock: checks on a committed lock, flags and copies

What reading a lock checks (it is outside input), the executable flags it records and how missing copies and value names
are refused; its keys and versions: `lock.md`.

- `base = false` records that the apply created the file: no base copy is stored and unapply removes it. Copies
  live at `.ctxm/base/<path>` and `.ctxm/rendered/<path>` (`copy_path`).
- A committed lock is outside input, so reading checks it as `template.toml` is checked: canonical paths
(`../../library/templates/README.md`), none inside `.ctxm/` (any letter case), known merge types, no duplicates, one or
  more
  listed templates per file, source and commit printable ASCII, each template's pin a commit id and a version in the
  grammar, named in the refusal (`../version-pins/README.md`, Checks).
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
- A default's name follows the same rule (`HistoryError::InvalidDefault`, on save and read); its value is text and never
  a template (`own-layer-defaults.md`). `[defaults]` needs format version 7 when it holds anything.
