---
covers: [crates/core/**]
reviewed: 2026-12-13
---
# Fragments, templates and merge types

Design: ADR-003, with ADR-011 for merge types (the code: `crates/core/src/merge_type.rs`, `MergeType`). Milestone 1
built *strategies*; TSK-005 replaced them with the merge types below.

- A **fragment** is one stored file, Markdown section or directory (for example a skill).
- A **template** is a folder with a `template.toml`: its fragments in order, each with a target path and a
  merge type; its joined templates (`link` or `copy`); its variable defaults.
- A fragment may suggest a default path. One fragment can land in `CLAUDE.md` in one template and in
  `docs/testing.md` in another.

## Merge types
A merge type is chosen per fragment and names one way to combine it with an existing file. The catalogue is
format-specific (ADR-011):

| Format | Merge types |
|---|---|
| any | `replace`, `skip-if-exists` |
| plain text | `append`, `prepend`, `append-unique` |
| Markdown | `markdown-merge`, `markdown-replace` |
| TOML | `toml-merge`, `toml-override` |
| JSON | `json-merge`, `json-override` |

- **Rule (ADR-011):** a handler declares the merge types it supports; any other is an error before anything is
  written.
- **Rule (ADR-011, ADR-020 §3):** when the target exists and none is set: Markdown uses
  `markdown-merge`, TOML `toml-merge`, JSON `json-merge`; anything else is skipped with a warning.
- **Rule (ADR-011):** no marker inside content selects behaviour (`<!-- ctxm:replace -->` is ordinary text). To
  append to some sections and replace others, apply two fragments to the same target, in order.
- **Rule (ADR-011):** a new problem gets a new merge type with golden vectors, not a flag or a marker.
- **Rule (ADR-003):** the template sets the target path, not the fragment.
- **Rule (ADR-003):** nothing is overwritten silently.
- **Rule (ADR-008):** a target path never leaves the project folder.
- **Rule (REQ-001 §1):** fragments apply in template order.

How an apply picks a target's handler (by extension) and which merge type it records:
`../../history/plans/apply/README.md`. The file format with an example: `template-toml.md`. How each format applies a
merge type: `../../formats/README.md`. Variables: `../../rendering/README.md`.

## Pages here
| Item | What it covers |
|---|---|
| `template-toml.md` | The `template.toml` format with a complete example |
| `flattening.md` | Resolving links: entry order, overriding, variables, cycles; the project's own layer on top |
| `target-rendering.md` | Format-2 `entry.target` rendering, deferred path checks, target preview, and extension note |
| `presets.md` | Library and template-local presets, grammar, pinned resolution, and extension note |
