---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# The .ctxm/ folder

Approved design (ADR-004); planned. Each project has `.ctxm/` holding:

- `ctxm.lock`: applied templates with their pinned `(source, commit)`, variable values, managed files.
- Per managed file, stored copies of **base** (the file before the first apply; may be absent) and **rendered** (the
  output of the last apply).

**current** is the file on disk. Local edits are `diff(rendered, current)`.

- **Rule (ADR-004):** local edits stay in the project.
- **Rule (ADR-004):** committing `.ctxm/` or ignoring it is the user's choice; the tool works either way (a fresh
  clone without `.ctxm/` treats the files as unmanaged).
- **Rule (ADR-005):** credentials never go in `.ctxm/`.

No embedded git repository: two stored copies per file are enough (ADR-004).
