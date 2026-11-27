---
covers: [crates/core/src/history/**, crates/core/src/draft/**, crates/project-fs/**]
reviewed: 2026-11-27
---
# The .ctxm/ folder

Approved design (ADR-004, ADR-014); model and lock built (TSK-013). Each project has `.ctxm/` at its root (the project
is the current directory, or `-C <dir>`) holding:

- `ctxm.lock`: the applied templates with their source and pin (a version and its commit, or a commit:
  `../version-pins/README.md`), the project's variable values, and the
  managed files.
- Per managed file, stored copies of **base** (the file before the first apply; absent when the apply created the
  file, and the lock says so) and **rendered** (the output of the last apply).
- `draft/`: the project's draft, when it has one (TSK-157): `draft.toml` and its own fragments' contents.
- `own.toml` and `own/`: the project's own layer once a draft is applied (TSK-167): its fragments' settings and
  contents.

**current** is the file on disk. Local edits are `diff(rendered, current)`.

| Item | What it covers |
|---|---|
| `lock.md` | The lock: its keys and versions, what the templates and files lists mean |
| `lock-checks.md` | The checks on a committed lock, the executable flags, missing copies, value names |
| `draft.md` | The draft: what it holds, where its files live, reading, storing and removing it, its checks |
| `draft-preview.md` | Starting a draft from a project and previewing it: files, line marks, difference to the disk |
| `draft-apply.md` | Applying a draft: the plan, what is given back, the own layer kept in `.ctxm/` and marked in the lock |
| `own-layer.md` | The own layer once applied: `own.toml`, `own/`, how plans read it, managed as `.` |
| `own-layer-unapply.md` | What an unapply does with the own parts when no template is left |
| `own-layer-defaults.md` | The template defaults the lock keeps for the own layer's rendered parts, and the unapply that reads them |

Pure core code; the real file system is behind `../project-files/README.md`.

## Rules
- **Rule (ADR-004):** local edits stay in the project.
- **Rule (ADR-004):** committing `.ctxm/` or ignoring it is the user's choice; the tool works either way (a fresh
  clone without `.ctxm/` treats the files as unmanaged).
- **Rule (ADR-014):** ctxm never edits `.gitignore`.
- **Rule (ADR-005):** credentials never go in `.ctxm/`.

No embedded git repository: two stored copies per file are enough (ADR-004).
