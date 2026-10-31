---
covers: [crates/core/src/history/**, crates/project-fs/**]
reviewed: 2026-10-12
---
# The .ctxm/ folder

Approved design (ADR-004, ADR-014); model and lock built (TSK-013). Each project has `.ctxm/` at its root (the project
is the current directory, or `-C <dir>`) holding:

- `ctxm.lock`: the applied templates with their pinned `(source, commit)`, the project's variable values, and the
  managed files.
- Per managed file, stored copies of **base** (the file before the first apply; absent when the apply created the
  file, and the lock says so) and **rendered** (the output of the last apply).

**current** is the file on disk. Local edits are `diff(rendered, current)`.

| Item | What it covers |
|---|---|
| `lock.md` | The lock: its keys and versions, where copies live, the checks on a committed lock, value names |

Pure core code; the real file system is behind `../project-files.md`.

## Rules
- **Rule (ADR-004):** local edits stay in the project.
- **Rule (ADR-004):** committing `.ctxm/` or ignoring it is the user's choice; the tool works either way (a fresh
  clone without `.ctxm/` treats the files as unmanaged).
- **Rule (ADR-014):** ctxm never edits `.gitignore`.
- **Rule (ADR-005):** credentials never go in `.ctxm/`.

No embedded git repository: two stored copies per file are enough (ADR-004).
