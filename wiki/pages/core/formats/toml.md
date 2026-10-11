---
covers: [crates/core/**, tests/vectors/toml/**]
reviewed: 2026-10-11
---
# TOML handler

Approved design (ADR-006); built in `crates/core/src/toml/` as `TomlHandler`. Unit of merge: table, then key. Parsing
and writing use `toml_edit`, so everything the fragment does not touch keeps its comments, spacing and order.

- **Byte-order mark:** `combine` does not strip it (TSK-026): the parser rejects a BOM. An update merges without
  marks, key by key, and keeps the file's first (TSK-038).
- **Rule (ADR-011):** the TOML merge types are `toml-merge` (the default; adds missing keys, the file's values win)
  and `toml-override` (the fragment's values win).

## Combine (`toml-merge`, `toml-override`)
- `toml-merge`: missing keys and tables of the fragment are added; a key already in the file keeps its value.
  `toml-override` is the same with the fragment's value winning per key; the old value's trailing comment stays.
- A new key goes after the last key of its table; a new top-level table is written after the tables already there (a
  new sub-table lands right after its parent), with a blank line above it. Comments above a fragment key or table
  come with it.
- A file written with `\r\n` line endings keeps them (`toml_edit` writes `\n`, so they are restored on output).
- Arrays of tables (`[[bin]]`), inline tables and arrays are not merged by element: they are taken or left as a
  whole (replaced only by `toml-override`).
- With no merge type set, an existing TOML target is `toml-merge`d (ADR-003, ADR-011). `replace` and `skip-if-exists`
  work as for other types; any other merge type (`append`, `markdown-merge` ...) returns
  `HandlerError::UnsupportedMergeType`, naming the target and the merge type.
- **Invalid content (TSK-007).** A file or fragment that is not valid TOML (a file that is not UTF-8 counts as invalid)
  leaves the file unchanged and returns a `WarningKind::Unreadable { source, problem: InvalidToml }` warning;
  `source` is `Existing` or `Fragment`, the text says `<target>: the existing file is invalid TOML, left unchanged` (or
  `the fragment`). It is a warning, not a `HandlerError`: `HandlerError` means the merge type does not exist for the
  handler, and a batch of fragments goes on to the other targets while the report names this one. Never
  `SkippedExisting`. The same variant, with `NotUtf8Text`, serves Markdown (`markdown/README.md`).

## Update (`merge`)
Per key first (ADR-004): each key of base, ours and theirs is compared by value. A key changed on one side only takes
that side (a key removed by the new render is removed); equal changes are no change; different changes of the same
key (a removal counts as a change) are a conflict. Tables on both sides are merged recursively. The file's layout and
comments win: comment-only changes in the new render are not carried over, and a value is compared as written
(`[1,2]` and `[1, 2]` differ). A conflict between plain values replaces the key's line with
the diff3-style markers of the line-based merge, with `key = value` for ours, original and theirs, so the key is
named with its full dotted path (`serde.version`) and its values. If base, ours or theirs is not valid TOML, or a
conflict involves a table or an array of tables (no single key line shows it), the line-based 3-way merge runs
instead. That fallback stays on invalid content: an update is never refused, it merges lines or shows a conflict.

- **Rule (ADR-006):** comments and formatting are preserved.
- **Rule (ADR-006):** golden vectors in `tests/vectors/toml/` (include Cargo.toml- and pyproject.toml-shaped files).
- `toml-merge` is the default merge type for existing TOML targets (ADR-003, ADR-011).

`toml_edit` pitfalls (line endings, dotted keys, how an `Item` renders): `handler-pitfalls.md`.
