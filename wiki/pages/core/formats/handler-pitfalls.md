---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/toml/**, tests/vectors/**]
reviewed: 2026-10-11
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
is written again. `markdown-replace` (ADR-011) needs the same guard.
- The Markdown plan composes each edit against the output before it (TSK-024): several edits at one offset leave one
  blank line between them, and a fragment preamble is always set apart by one blank line. Moving any decision from the
  untouched text to the output changes results for other multi-edit shapes: list joining stays decided on the
  untouched text. Diff base and branch over a file-by-fragment matrix (`../../testing/probe-matrices.md`) and group
  the changed lines by file: a file that changes on one or two fragments is the unintended change.

## Edge shapes every handler must survive
- CRLF files, a BOM, no final line break, empty file or fragment. A merge that adds nothing returns the file byte for
  byte, also for files empty in substance (`"\n"`, `"\r\n"`). A fragment starting with a BOM: check it never reaches
  the middle of the file (stripped before merging, ADR-014; `markdown/merge-and-replace.md`). The 3-way update
  needs the same: a handler overriding `merge` wraps it in `byte_order_mark::merge_unmarked` (TSK-038).
- A fragment with front matter, or a subsection that comes before its parent. A fragment that starts with a `---`
  horizontal rule is not front matter: ask the parser (`Options::ENABLE_YAML_STYLE_METADATA_BLOCKS`, first event is
  `Tag::MetadataBlock`) instead of scanning for the closing `---`, which dropped the text between two rules.
- A former replace-marker line anywhere (ordinary text since ADR-011).
- Duplicate headings, setext headings, trailing `#`s, headings inside quotes, HTML comments and indented code.
- Dotted keys, arrays of tables and inline tables in TOML.
- A conflict that cannot be shown per unit (a table or an array of tables): fall back to the line-based merge.
Cases worth having as vectors: `../../testing/golden-vectors.md`.

## `toml_edit` 0.22
- `DocumentMut::parse` then `to_string()` writes every line ending as `\n`; the handler restores the file's ending
  itself (`crates/core/src/toml/line_ending.rs`).
- In a dotted table (`a.b = 1`, `serde.workspace = true`) the key the merge sees is only the last segment. Build
  conflict text and messages from the full path.
- `Item::to_string()` of a table renders its body (`k = 2`) and of an array of tables an inline array. Neither is a
  `key = value` line, so a conflict on them uses the line-based merge.
