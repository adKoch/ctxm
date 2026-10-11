---
covers: [crates/core/**, crates/project-fs/**]
reviewed: 2026-10-11
---
# The .ctxm/ folder

Approved design (ADR-004, ADR-014); planned. Each project has `.ctxm/` at its root (the project is the current
directory, or `-C <dir>`) holding:

- `ctxm.lock`: the applied templates with their pinned `(source, commit)`, the project's variable values, and the
  managed files.
- Per managed file, stored copies of **base** (the file before the first apply; absent when the apply created the
  file, and the lock says so) and **rendered** (the output of the last apply).

**current** is the file on disk. Local edits are `diff(rendered, current)`.

## The lock (TSK-013)
- A TOML file, readable by hand, with a stable order and a format version number; reading back what was saved gives
  the same history.
- Per template: name, source, commit. Per project value: name and value. Per managed file: its canonical path
  (`../library/templates.md`), merge type and executable flag.
- The executable flag comes from the library model (`../library/README.md`).
- Project value names follow the template variable-name rule: identifiers, none reserved (`project`, `true` ...);
  saving or reading others fails with the same named error as for template variables (`../rendering/README.md`).
- The history model and the lock format are pure core code; the real file system is behind `project-files.md`.

## Rules
- **Rule (ADR-004):** local edits stay in the project.
- **Rule (ADR-004):** committing `.ctxm/` or ignoring it is the user's choice; the tool works either way (a fresh
  clone without `.ctxm/` treats the files as unmanaged).
- **Rule (ADR-014):** ctxm never edits `.gitignore`.
- **Rule (ADR-005):** credentials never go in `.ctxm/`.

No embedded git repository: two stored copies per file are enough (ADR-004).
