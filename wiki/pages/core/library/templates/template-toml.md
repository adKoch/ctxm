---
covers: [crates/core/src/library/manifest.rs, crates/core/src/library/manifest/**, crates/core/src/library/paths.rs, crates/core/src/library/store.rs, tests/fixtures/library/**]
reviewed: 2026-12-13
---
# The template.toml format

Built in TSK-010 (ADR-003, ADR-007, ADR-011). Code: `crates/core/src/library/` (`Manifest` reads, `flatten`
resolves). Fixtures: `tests/fixtures/library/`.

## Library layout the core expects
The `LibraryStore` port (`store.rs`) answers: a template's `template.toml` text, fragment existence/bytes/files,
template names, and library presets (`read_preset`, `list_presets`, `presets.md`). `link` names and `fragment`
paths resolve relative to the referring template's section (`local/` now, `sub/<name>/` later). The fixture library
uses `templates/<name>/template.toml` and `fragments/<path>`; the git adapter's layout: `../git-library-adapter.md`.

## Canonical paths
Format-1 targets, fragment paths, link names and `flatten`'s template name share one form (`check_relative`, never
normalised): `/`-separated; not empty, absolute (`/x`, `C:`) or containing `..`; no `\`, empty or `.` segment, or
trailing `/`; no control or invisible/separating char (Unicode Cf, Zl, Zp in `paths.rs`); no segment ending in a dot
or space. Adapters check symlinks. Errors and previews escape names. `check_storable` (`../joining.md`) also forbids
`.git` segments and `(`, `)`, `,` (preset syntax); existing templates and locks stay readable via `check_relative`.
Probes: `../../../testing/library-probes/library-path-probes.md`.

## Manifest format
Optional `[template] format` defaults to `1` (literal targets, no `[presets]`). Format `2` defers target checks to
rendering (`target-rendering.md`) and allows `[presets.<name>]` (`presets.md`); unknown integers fail. `link` stays
preset-free.

## Complete example
```toml
[template]
description = "Rust project: the base workflow plus Rust conventions"
forked-from = ["claude-base@0123abc"]   # set by join by copy (TSK-022); recorded, never followed

[variables]                           # defaults, strings only
test_command = "cargo test"

[[entry]]                             # a link: the linked template's entries land here
link = "claude-base"                  # or "claude-base@2.1-a": that released version

[[entry]]                             # a fragment with its target and merge type
fragment = "rust/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"         # optional; absent means the handler default (ADR-011)
render = true                         # optional, default false: fill in variables (ADR-007; TSK-011)

[[entry]]
fragment = "rust/rustfmt.toml"
target = "rustfmt.toml"
merge-type = "toml-merge"
```
Unknown keys are refused, so a typo is an error.

## Entries
- `[[entry]]` tables are the template's order: `link` alone, or `fragment` plus `target`. A `link` with any other key
  is refused.
- A `link` is `<name>` or `<name>@<version>` (REQ-010 A1.1): a name may hold `@`, and the last `@` separates a version
  when one follows it (`team@2.0@1.1` is `team@2.0` at 1.1). `TemplateReference::parse` reads it:
  `../versions/README.md`. `Manifest` keeps the link as written, and flattening still reads it whole as a name.
  `forked-from`'s `@` separates a commit, never a version.
- `fragment`, `target` and `link` use the canonical form. The merge type must be one of ADR-011's names. Whether the
  target's handler supports it is checked by `FormatHandler::check_merge_type`, at a save (TSK-101) and at an apply,
  which runs it for every entry before the first write (ADR-011; `../../formats/merge-types.md`).
- Errors name the template, the entry and the reason.

## Variable names
A name must match `[A-Za-z_][A-Za-z0-9_]*` and not be `project` or a Jinja literal (`true`, `false`, `none`, `True`,
`False`, `None`, `not`). Otherwise `InvalidVariable` names it, escaped. Project values, which the lock holds since
TSK-013, too.

## Flattening
Entries, overriding, variables and cycles: `flattening.md`.

## Room left
- Template identity and the override key are bare strings, right while only `local/` exists. With `sub/<name>/` they
  must carry the section, or `base` in two sections collides.
- Join by copy (TSK-022) writes `forked-from` (an array), which flattening ignores: `../joining.md`. `compose`
  (TSK-069) writes `description` too, any Markdown text, kept exactly.
- A description may span several lines (a multi-line string, REQ-003 §2.3). `Manifest::replace_description` changes
  it and keeps every other byte: `../writes/editing-descriptions.md`.
- Rendering reads `render` and the variables.

See `target-rendering.md`, `presets.md`, `../joining.md`, `README.md`, `../../rendering/README.md`.
