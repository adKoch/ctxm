---
covers: [crates/core/**, tests/vectors/**]
reviewed: 2026-10-11
---
# Plain text and whole-file handlers

Approved design (ADR-006); built in `crates/core` (`text/`, `whole_file/`).

## Contract

> TSK-005 replaces this with merge types (ADR-011); the description below is the milestone-1 code.
- **Rule (ADR-011):** plain text supports `append`, `prepend` and `append-unique` (adds only lines the file lacks;
  today `skipping_duplicate_lines()`); every file supports `replace` and `skip-if-exists`.

`FormatHandler::combine` takes a `Combination` (target name, `existing`, `fragment`, optional `Strategy`) and returns
`Combined` (new content plus `Warning`s). Content is bytes (`&[u8]`, `Vec<u8>`), so a binary file is never converted
to text. A `Combination` always has an existing file: when the target does not exist the caller writes the fragment
itself, since no strategy applies.

## Plain text (`TextHandler`)
Block append and prepend, `replace`, `skip-if-exists`. `TextHandler::skipping_duplicate_lines()` drops fragment lines
that already exist in the file; the rest keep the fragment's order. Blank lines are always kept, repeats inside the
fragment are kept (only the file decides what is a duplicate), and `\n` or `\r\n` endings do not affect the match. A
missing final line break in the first block is added when something follows it.
- `key-merge` (and any other strategy the handler lacks) returns `HandlerError::UnsupportedStrategy`.
- With no strategy set and an existing target, the file is unchanged and a warning names it (ADR-003: skip with a
  warning; the file name comes from the TSK-002 acceptance criteria).

## Whole file (`WholeFileHandler`)
For binary or unknown types. Only `replace` or `skip-if-exists`; `append` and `prepend` return
`HandlerError::UnsupportedStrategy`.
- **Rule (ADR-006):** whole-file handling offers `replace` or `skip-if-exists` only.
- **Rule (ADR-003):** with no strategy set, a target of unknown type is skipped with a warning.

`skip-if-exists` and the no-strategy case return the existing content plus a `Warning` (`SkippedExisting`,
`SkippedWithoutStrategy`).

## Update merge
The `FormatHandler::merge(base, ours, theirs)` default is a line-based 3-way merge (`diffy`) on text and returns
`MergeOutcome::Clean` or `Conflicted`; a conflict carries diff3-style markers (`<<<<<<< ours`, `||||||| original`,
`=======`, `>>>>>>> theirs`) so both sides and the base stay visible. Markdown and TOML override `merge` to merge
their own unit.

Golden vectors: `tests/vectors/text/` and `tests/vectors/whole-file/` (ADR-006).
