---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# Rendering

Variables are filled in by MiniJinja (ADR-007); planned.

- Jinja syntax; templates loaded at runtime. Rejected: Askama, Tera, Handlebars (ADR-007).
- Fragments often contain literal `{{ }}` (for example GitHub Actions), so rendering is opt-in.
- Built-in variables: `project.name`, `project.path`.

- **Rule (ADR-007):** rendering is opt-in per fragment (a flag in `template.toml` or a `.j2` suffix); other
  fragments are copied verbatim.
- **Rule (ADR-007):** render first, then merge. The 3-way merge works on rendered text; changing a variable is
  treated like a template update.
- **Rule (ADR-007):** variable precedence: template defaults, then the joining (outer) template, then project values
  in `.ctxm/ctxm.lock`; later wins.
- **Rule (ADR-007):** rendering errors are reported per fragment before anything is written.

See `../history/README.md`, `../library/templates.md`.
