---
covers: [crates/core/**, tests/vectors/toml/**]
reviewed: 2026-10-13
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
  `SkippedExisting`. Markdown uses the same variant with `NotUtf8Text` (`markdown/README.md`).

## Update (`merge`)
Per key first (ADR-004): a key changed on one side only takes that side (a key removed by the new render is removed);
equal changes are no change; different changes of the same key (a removal counts) are a conflict. Tables on both
sides merge recursively. The file's layout and comments win: comment-only changes in the new render are dropped, and
a value is compared as written (`[1,2]` and `[1, 2]` differ). A conflict between plain values replaces the key's line
with a marked block (`conflict-markers.md`) of `key = value` lines for ours, original and theirs, naming the full
dotted path (`serde.version`). If an input is not valid TOML, or a conflict involves a table or an array of tables
(no key line shows it), the line-based 3-way merge runs instead: an update is never refused.

- **Rule (ADR-006):** comments and formatting are preserved.
- **Rule (ADR-006):** golden vectors in `tests/vectors/toml/` (include Cargo.toml- and pyproject.toml-shaped files).
- `toml-merge` is the default merge type for existing TOML targets (ADR-003, ADR-011).

`toml_edit` pitfalls (line endings, dotted keys, how an `Item` renders): `handler-pitfalls.md`.
