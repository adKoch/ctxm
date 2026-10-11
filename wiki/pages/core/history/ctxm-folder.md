---
covers: [crates/core/src/history/**, crates/project-fs/**]
reviewed: 2026-10-12
---
# The .ctxm/ folder

Approved design (ADR-004, ADR-014); model and lock built (TSK-013). Each project has `.ctxm/` at its root (the project is the current
directory, or `-C <dir>`) holding:

- `ctxm.lock`: the applied templates with their pinned `(source, commit)`, the project's variable values, and the
  managed files.
- Per managed file, stored copies of **base** (the file before the first apply; absent when the apply created the
  file, and the lock says so) and **rendered** (the output of the last apply).

**current** is the file on disk. Local edits are `diff(rendered, current)`.

## The lock (TSK-013, `crates/core/src/history/`)
- `version = 1`, then `[values]`, `[[templates]]` (`name`, `source`, `commit`) and `[[files]]` (`path`, `template`,
  `merge_type`, `executable`, `base`). Templates sort by name, files by path, values by name; `render_lock` and
  `parse_lock` convert, and reading back what was saved gives the same history. Unknown keys and other versions are
  refused (the error names the line).
- `base = false` records that the apply created the file: no base copy is stored and unapply removes it. Copies
  live at `.ctxm/base/<path>` and `.ctxm/rendered/<path>` (`copy_path`).
- A committed lock is outside input, so reading checks it as `template.toml` is checked: canonical paths
  (`../library/templates.md`), none inside `.ctxm/` (any letter case), known merge types, no duplicates, a listed
  template per file, source and commit printable ASCII.
- The executable flag is `ManagedFile.executable`, written to the file. The apply fills it from the library
  model's flag (TSK-025: `FlatEntry`, once merged; `../library/README.md`).
- Project value names follow the template variable-name rule by the same check (`problem_with`): identifiers, none
  reserved (`project`, `true` ...). Others give `HistoryError::InvalidValue` on save and read, with the same
  `VariableProblem` text as template variables (`../rendering/README.md`).
- Pure core code; the real file system is behind `project-files.md`.

## Rules
- **Rule (ADR-004):** local edits stay in the project.
- **Rule (ADR-004):** committing `.ctxm/` or ignoring it is the user's choice; the tool works either way (a fresh
  clone without `.ctxm/` treats the files as unmanaged).
- **Rule (ADR-014):** ctxm never edits `.gitignore`.
- **Rule (ADR-005):** credentials never go in `.ctxm/`.

No embedded git repository: two stored copies per file are enough (ADR-004).
