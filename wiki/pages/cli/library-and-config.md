---
covers: [crates/cli/**, docs/**]
reviewed: 2026-10-11
---
# Library location and configuration

Approved design (ADR-014); planned (TSK-027).

## Where the library is
The library is a git repository (`../core/library/storage-and-pins.md`). The CLI finds it in this order, and says
which one it used:
1. `ctxm config library <path>`, stored in `~/.config/ctxm/config.toml`;
2. otherwise the `CTXM_LIBRARY` environment variable;
3. otherwise the default, `~/.local/share/ctxm/library`.

- **Rule (ADR-014):** the library is a git repository, default `~/.local/share/ctxm/library`, overridden by
  `CTXM_LIBRARY`, then by `ctxm config library <path>`.
- **Rule (ADR-014):** `ctxm library init` creates the library with the `local/` layout and a first commit.

`library init` makes `local/templates/` and `local/fragments/` and one commit; on an existing library it refuses and
changes nothing. The home and XDG directories come from the environment, so tests point them at temporary folders.

## Where a project's history is
`<project>/.ctxm/` (`../core/history/ctxm-folder.md`).
- **Rule (ADR-014):** ctxm never edits `.gitignore`; committing `.ctxm/` is the user's choice (ADR-004).

Tests: `../testing/e2e.md`.
