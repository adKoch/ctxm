---
covers: [crates/core/**, tests/vectors/toml/**]
reviewed: 2026-10-11
---
# TOML handler

Approved design (ADR-006); built in `crates/core/src/toml/` as `TomlHandler`. Unit of merge: table, then key. Parsing
and writing use `toml_edit`, so everything the fragment does not touch keeps its comments, spacing and order.

> TSK-005 replaces this with merge types (ADR-011); the description below is the milestone-1 code.
- **Rule (ADR-011):** the TOML merge types are `toml-merge` (the default; adds missing keys, the file's values win)
  and `toml-override` (the fragment's values win); `TomlHandler::overriding()` becomes `toml-override`.

## Combine (`key-merge`)
- Missing keys and tables of the fragment are added; a key already in the file keeps its value.
  `TomlHandler::overriding()` is the same with the fragment's value winning per key; the old value's trailing comment
  stays. The fragment is "marked to override" by choosing that constructor (the caller maps the template's setting).
- A new key goes after the last key of its table; a new top-level table is written after the tables already there (a
  new sub-table lands right after its parent), with a blank line above it. Comments above a fragment key or table
  come with it.
- A file written with `\r\n` line endings keeps them (`toml_edit` writes `\n`, so they are restored on output).
- Arrays of tables (`[[bin]]`), inline tables and arrays are not merged by element: they are taken or left as a
  whole (replaced only when overriding).
- With no strategy set, an existing TOML target is key-merged (ADR-003). `replace` and `skip-if-exists` work as for
  other types; `append` and `prepend` return `HandlerError::UnsupportedStrategy`.
- A file or fragment that is not valid TOML leaves the file unchanged with a `SkippedExisting` warning. That names
  the wrong reason; a proper error is proposed (`records/.../proposed/handler-error-for-invalid-content.md`).

## Update (`merge`)
Per key first (ADR-004): each key of base, ours and theirs is compared by value. A key changed on one side only takes
that side (a key removed by the new render is removed); equal changes are no change; different changes of the same
key (a removal counts as a change) are a conflict. Tables on both sides are merged recursively. The file's layout and
comments win: comment-only changes in the new render are not carried over, and a value is compared as written
(`[1,2]` and `[1, 2]` differ). A conflict between plain values replaces the key's line with
the diff3-style markers of the line-based merge, with `key = value` for ours, original and theirs, so the key is
named with its full dotted path (`serde.version`) and its values. If base, ours or theirs is not valid TOML, or a
conflict involves a table or an array of tables (no single key line shows it), the line-based 3-way merge runs
instead.

- **Rule (ADR-006):** comments and formatting are preserved.
- **Rule (ADR-006):** golden vectors in `tests/vectors/toml/` (include Cargo.toml- and pyproject.toml-shaped files).
- `key-merge` is the default strategy for existing TOML targets (ADR-003).

`toml_edit` pitfalls (line endings, dotted keys, how an `Item` renders): `handler-pitfalls.md`.
