---
covers: [crates/core/src/library/**, tests/fixtures/library/**]
reviewed: 2026-10-12
---
# The template.toml format

Built in TSK-010 (ADR-003, ADR-007, ADR-011). Code: `crates/core/src/library/` (`Manifest` reads, `flatten`
resolves). Fixtures: `tests/fixtures/library/`.

## Library layout the core expects
The `LibraryStore` port (`store.rs`) answers: the text of a template's `template.toml` by name, whether a fragment
exists at a path, a fragment's bytes, and the template names. `link` names and `fragment` paths resolve relative to
the referring template's own library section (`local/` now, `sub/<name>/` later). The fixture library uses
`templates/<name>/template.toml` and `fragments/<path>`; the git adapter's layout: `storage-and-pins.md`.

## Canonical paths
Targets, fragment paths, link names and the template name given to `flatten` share one form, checked by
`check_relative` and refused, never normalised, so a path has one spelling: `/`-separated; not empty, absolute
(`/x`, `C:`) or containing `..`; no `\`, no empty or `.` segment, no trailing `/`; no control character and no
invisible or separating one (Unicode Cf, Zl, Zp, from an explicit list in `paths.rs`); no segment ending in a dot
or a space. Symlink escapes are for the adapters. Errors and the preview print names escaped, so a name cannot
forge a line. Probes: `../../testing/library-path-probes.md`.

## Complete example
```toml
[template]
description = "Rust project: the base workflow plus Rust conventions"
forked-from = "claude-base@0123abc"   # set by join by copy (TSK-022); recorded, never followed

[variables]                           # defaults, strings only
test_command = "cargo test"

[[entry]]                             # a link: the linked template's entries land here
link = "claude-base"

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
- `fragment`, `target` and `link` use the canonical form. The merge type must be one of ADR-011's names. Whether the
  target's handler supports it is checked only in `combine`, so the apply (TSK-013) must run `combine` for every
  entry before the first write (ADR-011: an error before anything is written).
- Errors name the template, the entry and the reason.

## Variable names
A name must match `[A-Za-z_][A-Za-z0-9_]*` and not be `project` or a Jinja literal (`true`, `false`, `none`, `True`,
`False`, `None`, `not`). Otherwise `InvalidVariable` names it, escaped. Project values (TSK-013) too.

## Flattening
`flatten(store, name)` returns the ordered entries (`fragment`, `target`, `merge_type`, `render`, `source`) and the
merged variables, or one error and nothing.
- A link is expanded in place. A template reached again (a diamond) adds nothing.
- Two entries are the same when fragment and target match. The first place wins the position; an own entry beats a
  linked one, otherwise the later one wins. `source` is the template whose settings won. The same pair twice in one
  template is refused.
- Variables: linked templates first, the linking template on top (ADR-007 precedence, up to the library level).
- A link back into a template being flattened is a cycle; the error lists the path (`a -> b -> a`).
- `Flattened::preview` prints the result.

## Room left
- Template identity and the override key are bare strings, right while only `local/` exists. With `sub/<name>/` they
  must carry the section, or `base` in two sections collides.
- Join by copy (TSK-022) writes the copied entries and `forked-from`, which flattening ignores; TSK-022 decides its
  final shape.
- Rendering reads `render` and the variables.

See `joining.md`, `templates.md`, `../rendering/README.md`.
