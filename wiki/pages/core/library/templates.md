---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# Fragments, templates and strategies

Approved design (ADR-003); `section-merge` is built (Markdown handler).

- A **fragment** is one stored file, Markdown section or directory (for example a skill).
- A **template** is a folder with a `template.toml`: its fragments in order, each with a target path and a
  strategy; its joined templates (`link` or `copy`); its variable defaults.
- A fragment may suggest a default path. One fragment can land in `CLAUDE.md` in one template and in
  `docs/testing.md` in another.

## Strategies
`append`, `prepend`, `replace`, `skip-if-exists`, `section-merge` (Markdown), `key-merge` (TOML).

- **Rule (ADR-003):** the template sets the target path, not the fragment.
- **Rule (ADR-003):** when the target exists and no strategy is set: Markdown uses `section-merge`, TOML uses
  `key-merge`, anything else is skipped with a warning.
- **Rule (ADR-003):** nothing is overwritten silently.
- **Rule (ADR-008):** a target path never leaves the project folder.

- **Rule (REQ-001 §1):** fragments apply in template order.

How each format applies a strategy:
`../formats/README.md`. Variables: `../rendering/README.md`.
