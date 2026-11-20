---
covers: [crates/core/src/text/**, crates/core/src/toml/**, crates/core/src/whole_file/**]
reviewed: 2026-10-12
---
# Probing a byte-order-mark change

Line-ending matrix: `../../method/probe-matrices.md`.

## Basic shapes (ADR-014)
Fragments `"\u{feff}## A\ny\n"`, `"\u{feff}"` alone, and a BOM file with a BOM fragment; check with `od -c` that one
BOM at most sits at offset 0 and none after it. Whole-file/text `replace` keeps the fragment's BOM; a `prepend` onto a
BOM file keeps the file's BOM first, and `append-unique` of a BOM line onto a BOM file adds nothing.

## What a change to BOM handling needs on top
- Strip the BOM on **both sides** of any comparison. Stripping it only from the fragment broke text `append-unique`:
  file `"\u{feff}a\n"` and fragment `"\u{feff}a\n"` matched on the base but gave `"\u{feff}a\na\n"` once only the
  fragment was stripped (the file's first line still carries the BOM). Applying the same template twice to a target
  it created is exactly this shape.
- Matrix: files `a\n`, `\u{feff}a\n`, `\u{feff}a\r\nb\r\n`, `\u{feff}`, `""`, `\u{feff}a`; fragments with and without
  a BOM, a BOM-only one, one repeating the file's first line. Run every merge type, diff base against branch, then
  grep the branch output for a BOM not at offset 0 (`grep -P '=> "(.+)\\u\{feff\}'` on `{:?}` output).
- `tests/e2e/tests/line_endings.rs` asserts that the file's bytes stay the suffix of a `prepend` result: moving a BOM
  to the front of a result may need that test changed too.
- `FormatHandler::merge` (3-way update) merges without any leading BOM and puts the file's (ours) back first
  (TSK-038). Matrix: file × base × theirs, each with and without a BOM, for every handler, compared with the same
  merge without marks (`crates/core/src/merge/tests.rs`). Include a conflicting shape: the file's BOM must lead the
  conflict text too.
- After a helper refactor, diff the previous round's output against the resubmission's as well: only the rows the
  fix targets may change (`../mutation-and-mode-probes/README.md`).
- Text `append` or `append-unique` onto a BOM-only file gave `"\u{feff}\nb\n"`, an empty first line (fixed in TSK-029).
