---
covers: [crates/core/**, tests/vectors/**]
reviewed: 2026-10-11
---
# Plain text and whole-file handlers

Approved design (ADR-006, ADR-011); built in `crates/core` (`text/`, `whole_file/`).

## Contract
- **Rule (ADR-011):** plain text supports `append`, `prepend` and `append-unique` (adds only lines the file lacks);
  every file supports `replace` and `skip-if-exists`.

`FormatHandler::combine` takes a `Combination` (target name, `existing`, `fragment`, optional `MergeType`) and returns
`Combined` (new content plus `Warning`s). Content is bytes (`&[u8]`, `Vec<u8>`), so a binary file is never converted
to text. A `Combination` always has an existing file: when the target does not exist the caller writes the fragment
itself, since no merge type applies.

## Plain text (`TextHandler`)
Block `append` and `prepend`, `replace`, `skip-if-exists`. `append-unique` appends only the fragment lines that are
not already in the file; the rest keep the fragment's order. Blank lines are always kept, repeats inside the
fragment are kept (only the file decides what is a duplicate), and `\n` or `\r\n` endings do not affect the match. A
missing final line break in the first block is added when something follows it.
- **Line endings** (`crates/core/src/line_ending.rs`, shared with Markdown): `append`, `prepend` and `append-unique`
  write the fragment's line breaks in the file's style and use it for the separator too. The file's style is that of
  its first line break, so a mixed file keeps its first one and its other lines stay as they are. A file with no
  line break yet (empty, or one line) takes the fragment's style, `\n` if neither has one. `replace` writes the
  fragment's bytes unchanged. A lone `\r` is not a line break; when a block ends in one, a CRLF separator adds only
  the `\n`, never `\r\r\n`. TOML has its own restore (`toml/line_ending.rs`).
- **Byte-order mark (ADR-014, TSK-026):** `append`, `prepend` and `append-unique` drop a leading BOM from the
  fragment, so it never lands inside the file; `replace` keeps the fragment's bytes. A `prepend` onto a file that has
  its own BOM puts the fragment after it, so the file's BOM stays first. `append-unique` compares the file's lines
  without its BOM, so re-applying a BOM template adds nothing. A file holding only a BOM is empty in substance: the
  fragment follows it with no separator line break (`"\u{feff}"` + `"b\n"` gives `"\u{feff}b\n"`). Shared helper:
  `crates/core/src/byte_order_mark.rs`.
- A merge type the handler lacks (for example `markdown-merge`) returns `HandlerError::UnsupportedMergeType`, which
  names the target and the merge type.
- With no merge type set and an existing target, the file is unchanged and a warning names it (ADR-003: skip with a
  warning; the file name comes from the TSK-002 acceptance criteria).

## Whole file (`WholeFileHandler`)
For binary or unknown types. Only `replace` or `skip-if-exists`; any other merge type returns
`HandlerError::UnsupportedMergeType`.
- **Rule (ADR-006):** whole-file handling offers `replace` or `skip-if-exists` only.
- **Rule (ADR-003):** with no merge type set, a target of unknown type is skipped with a warning.

`skip-if-exists` and the no-merge-type case return the existing content plus a `Warning` (`SkippedExisting`,
`SkippedWithoutMergeType`).

## Update merge
The `FormatHandler::merge(base, ours, theirs)` default is a line-based 3-way merge (`diffy`) on text and returns
`MergeOutcome::Clean` or `Conflicted`; a conflict carries diff3-style markers (`<<<<<<< ours`, `||||||| original`,
`=======`, `>>>>>>> theirs`) so both sides and the base stay visible. Markdown and TOML override `merge` to merge
their own unit.
- **Byte-order mark (ADR-014, TSK-038):** every `merge` runs in `byte_order_mark::merge_unmarked`: the three merge
  without a leading BOM and the file's own (ours) goes back in front, also of a conflict. A render's BOM never
  reaches the file. An overriding `merge` wraps the same way. Vectors: `update-*-bom-*`; matrix: `merge/tests.rs`.

Golden vectors: `tests/vectors/text/` and `tests/vectors/whole-file/` (ADR-006).
