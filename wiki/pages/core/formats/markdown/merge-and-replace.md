---
covers: [crates/core/src/markdown/**, tests/vectors/markdown/**]
reviewed: 2026-10-11
---
# Markdown merge and replace

How `combine` changes a file; sections and matching: `README.md`.

- **`markdown-merge`** (the default for an existing Markdown target, ADR-003). For each fragment section, from the top:
  - A matched file section gets the fragment's own text appended after its own text, before its first subsection. A
    list item joins a list that ends the section; other text is set apart by one blank line. Subsections merge the
    same way, recursively.
  - No match: the whole fragment section (with its subsections) is added at the end of its parent's text, or at the
    end of the file for a top-level one.
- **`markdown-replace`.** A matched file section, subsections included, becomes the fragment section: the file's
  heading line stays, the fragment's text and subsections follow. The fragment's subsections are not matched on
  their own. A fragment section with no match is added as in `markdown-merge`. A replaced section swallows edits
  planned inside it (`../pitfalls/handler-pitfalls.md`).
- **Both.** Text before the fragment's first heading (the preamble) goes to the end of the file. Everything outside
  the edits stays byte-identical. The fragment is first written in the file's line ending (a mixed file keeps its
  first line break's style; a file with none takes the fragment's); inserted blocks end with a line break. A lone
  `\r` is no line break: a CRLF break after one adds only `\n`. A leading BOM stays first. `replace` keeps the
  fragment's bytes.

## Spacing of inserted text (TSK-024)
- **Composed against the output.** The edit plan (`edits.rs`) composes each block's leading break and blank line
  against the output before it, not the untouched text, so several edits at one offset leave exactly one blank
  line between them.
- **List joining** is decided against the untouched text, as before: a section-body append that starts with a list
  item joins a list that ends the section. The preamble never joins a list: it is always one blank line after what
  precedes it.
- **Nothing before.** The first block of an empty file has no blank line before it.
- **Empty in substance** (a BOM and line breaks only: `"\u{feff}"`, `"\n"`, `"\r\n"`, `"\r"`): the file is treated as
  empty. The BOM stays first, the fragment follows with no blank line before or after it, in the file's line
  ending where it has one, else the fragment's. A fragment that adds nothing leaves the file byte-identical.

## Fragment BOM and gaps (ADR-014)
- **Rule (ADR-014):** a leading byte-order mark in a fragment is stripped before merging; the file's own BOM stays.
- **Rule (ADR-014):** gaps between a fragment's sections collapse to exactly one blank line; blank lines inside a
  section are kept.

Collapsing is TSK-024; stripping is TSK-026 (done in `markdown/mod.rs` before the merge reads the fragment, so a
BOM-only fragment is empty in substance; the text handler's appends do the same, `../text-and-whole-file.md`).
Whole-file `replace` keeps the fragment's bytes. TOML rejects a BOM in the parser, and stays so (`../toml/README.md`).
