---
covers: [crates/core/**, tests/vectors/toml/**]
reviewed: 2026-10-31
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
- Line endings: `toml_edit` writes `\n`; `line_ending.rs` restores the file's. A CRLF-only file gets `\r\n`
  throughout. In a mixed file (TSK-050) a line kept from the file keeps its own ending and a line the merge writes
  (new or changed key, marker) takes the style of the first break, found by a line diff (`diffy`) of input and output.
- An update gives a file without a final line break one (`toml_edit`), LF or mixed.
- Arrays of tables (`[[bin]]`), inline tables and arrays are not merged by element: they are taken or left as a
  whole (replaced only by `toml-override`).
- With no merge type set, an existing TOML target is `toml-merge`d (ADR-003, ADR-011). `replace` and `skip-if-exists`
  work as for other types; any other merge type (`append`, `markdown-merge` ...) returns
  `HandlerError::UnsupportedMergeType`, naming the target and the merge type.
- **Invalid content (TSK-007).** A file or fragment that is not valid TOML
  leaves the file unchanged with a `WarningKind::Unreadable { source, problem: InvalidToml }` warning (`source`:
  `Existing` or `Fragment`): `<target>: the existing file is invalid TOML, left unchanged` (or `the fragment`). Not a
  `HandlerError` (that means the merge type does not exist), so a batch goes on to the other targets. Never
  `SkippedExisting`. Markdown uses the same variant with `NotUtf8Text` (`../markdown/README.md`).

The 3-way update (`merge`: per key, comments kept, conflicts as marked blocks): `update.md`.

`toml_edit` pitfalls (line endings, dotted keys, how an `Item` renders): `../pitfalls/handler-pitfalls.md`.
