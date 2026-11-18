---
covers: [crates/core/src/registry/**]
reviewed: 2026-10-12
---
# Registry

Approved design (ADR-004 decision 7); built in TSK-016 (`crates/core/src/registry/`). The registry lists, per
template name, the absolute paths of the projects on this machine that use it.

- It exists only so `update --all <template>` can reach projects; it holds no history.
- **Rule (ADR-004):** a missing project is flagged, not an error.

History stays in each project's `.ctxm/` (`ctxm-folder/README.md`).

## Where it lives
Per machine, with the user's ctxm data, outside the library: `~/.local/share/ctxm/registry.toml` (or under
`XDG_DATA_HOME`). ADR-004 says "the library keeps a registry"; the TSK-016 task item places it outside the library's
git history so it is never committed, shared or synced (paths are only meaningful on one machine). The file adapter
is the CLI's (`../../cli/update-all/README.md`).

## Model and format (pure, no file access)
- `Registry`: `BTreeMap<template, BTreeSet<path>>`, so each path is listed once and both are sorted. `register`
  (idempotent), `unregister`, `contains`, `projects(template)` (path order; empty for an unknown template).
- `render_registry` / `parse_registry`: TOML, `version = 1` and a `[templates]` table of arrays. A parse reads the
  version first (another one is `UnsupportedVersion`), refuses unknown keys and relative paths (`Unreadable`, the
  parser's text escaped, with its line). Nothing is guessed.
- `unregister(template, path)` (TSK-036, `ctxm unapply` once the template leaves the project's history) removes
  the path; a template left with no project is dropped, so it is not rendered as an empty array. Unregistering a
  path not listed changes nothing.
- `every_project()` (TSK-046, the API's `listProjects`) gives each path once as a `RegisteredProject { path,
  templates }`, in path order with its templates in name order; an empty registry gives none.
- A project that applies the template again after its `.ctxm/` was removed is not listed twice.
- A project with several templates (REQ-009) is listed under each: `apply` of an added template registers it under
  that one, `unapply --template` unregisters it from the one taken out only
  (`crates/cli/src/commands/unapply/registered.rs`); pinned by `cli_several_templates_status.rs` (TSK-166).
