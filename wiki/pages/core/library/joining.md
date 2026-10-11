---
covers: [crates/core/**]
reviewed: 2026-10-12
---
# Joining templates

Approved design (ADR-003). Join by link and the flattened preview are built (TSK-010; details and the position of
overridden entries in `template-toml.md`); join by copy is planned (TSK-022). Joining makes a new template from
others.

## By link
The new template references its sources and follows their updates.
- **Rule (ADR-003):** cycles are rejected.
- **Rule (ADR-003):** a source reached twice (a diamond) is included once.
- **Rule (ADR-003):** the new template's own entries override linked ones.

## By copy
Fragments are copied into the new template, which records `forked-from: <template>@<commit>` and never follows the
source (ADR-003).

## Flattened preview
- **Rule (ADR-003):** the flattened result of a template (everything resolved, in order) can be previewed before
  applying. It is essential for long link chains.

## Sharing between projects
Related projects (for example a game and its art project) share through a shared template, never project-to-project
links.
- **Rule (ADR-003):** data flows only library to projects.

Variable precedence across joined templates: `../rendering/README.md`.
