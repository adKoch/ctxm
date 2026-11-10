---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/toml/**, crates/core/src/json/**, tests/vectors/**]
reviewed: 2026-11-10
---
# Handler pitfalls

What reviews of the text, Markdown and TOML handlers found. Each item is a way a handler broke the ADR-006 rule that
an apply changes only what it must.

## Line endings and BOM
- Count `\r\n` as a line ending in every handler. A handler that writes new lines uses the file's ending, and an
  unrelated line must not change its ending. Text and Markdown share `crates/core/src/line_ending.rs`: detect the
  file's style (first line break) and write the fragment in it before inserting; a separator is not enough, since a
  fragment's own lines carry its style.
- Comparing lines from two sources: `str::lines()` strips `\r\n`, but `split_inclusive('\n')` followed by
  `trim_end_matches('\n')` leaves the `\r`, so the same line of a CRLF file and an LF fragment differs. Normalize both
  the same way before comparing.
- A UTF-8 BOM (`\u{feff}`) at the start of a file stays first and is not part of the first line's text or title.

## Offset-based edit plans
A handler that plans edits (insert at, replace a range) against the untouched text and applies them in one pass, sorted
by start, must skip an edit that lands inside a replaced range, or the cursor moves back and text the replace removed
is written again. `markdown-replace` (ADR-011) needs the same guard. JSON's `edits.rs` reports the overlap instead
(`applied` gives `None`), and the update then merges lines (`json/update/`).
- The Markdown plan composes each edit against the output before it (TSK-024): several edits at one offset leave one
  blank line between them, and a fragment preamble is always set apart by one blank line. Moving any decision from the
  untouched text to the output changes results for other multi-edit shapes: list joining stays decided on the
  untouched text. Diff base and branch over a file-by-fragment matrix (`../../testing/probe-matrices.md`) and group
  the changed lines by file: a file that changes on one or two fragments is the unintended change.

## Edge shapes every handler must survive
The inputs to try, from CRLF and BOM files to TOML dotted keys: `edge-shapes.md`.

## `diffy` 0.4
- A full line alignment of two texts (every line as context, insert or delete): `DiffOptions::new()
  .set_context_len(usize::MAX).create_patch(old, new)` gives one hunk listing every line, or no hunk when nothing
  changed; unlimited context does not overflow (TSK-050, `crates/core/src/toml/line_ending.rs`).
- With no context lines, `HunkRange` starts are 1-based except an empty range, which names the line it follows
  (`markdown/restore.md`).
- A 3-way line merge can align a rewritten block as new lines plus a deletion that both sides made, and then come out
  clean with the other side's deletion dropped (TSK-107). Pure-line form: base `x ] A P }`, ours `H A1 P1 ] }`,
  theirs `x ] }` merges clean to ours. A handler that falls back to `merge_lines` after finding a conflict of its own
  must not return that clean result: JSON makes the whole file a conflict (`json/update/conflicts.md`, TSK-115).

## `toml_edit` 0.22
- `DocumentMut::parse` then `to_string()` writes every line ending as `\n`; the handler restores the file's ending
  itself (`crates/core/src/toml/line_ending.rs`).
- In a dotted table (`a.b = 1`, `serde.workspace = true`) the key the merge sees is only the last segment. Build
  conflict text and messages from the full path.
- `Item::to_string()` of a table renders its body (`k = 2`) and of an array of tables an inline array. Neither is a
  `key = value` line, so a conflict on them uses the line-based merge.
