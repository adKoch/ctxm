---
covers: [crates/core/**, tests/vectors/markdown/**]
reviewed: 2026-10-12
---
# Markdown handler

Approved design (ADR-006, ADR-003, ADR-004, ADR-011); built in `crates/core/src/markdown/` (`MarkdownHandler`). Unit
of merge: the heading section (a heading and its text up to the next heading).

- **Rule (ADR-011):** the Markdown merge types are `markdown-merge` (the default) and `markdown-replace` (each
  fragment section replaces the matching file section with its subsections; new sections are added). No marker in
  the content selects behaviour: a `<!-- ctxm:replace -->` line is ordinary text.

- **Sections.** `pulldown-cmark` (no default features) finds top-level headings: a `#` line in a code fence, quote or
  list is text. ATX and setext headings count. YAML front matter is skipped, not merged: in the file it is not a
  heading, and a fragment's is dropped. The parser decides what front matter is (`strip_front_matter` in `lines.rs`
  reads its first event): a closed `---` ... `---` (or `...`) block at the very start. A leading `---` rule without
  such a block is ordinary text and is kept. A section's subsections are inside it. Titles compare with inner whitespace
  collapsed, case-sensitive, and also by heading level.
- **Matching.** Both merge types look for a file section with the same level and title (searched below the matched
  parent). A file section takes part once per combine, so a repeated fragment section is added as a new one.
- **`markdown-merge`** (the default for an existing Markdown target, ADR-003). For each fragment section, from the top:
  - A matched file section gets the fragment's own text appended after its own text, before its first subsection. A
    list item joins a list that ends the section; other text is set apart by one blank line. Subsections merge the
    same way, recursively.
  - No match: the whole fragment section (with its subsections) is added at the end of its parent's text, or at the
    end of the file for a top-level one.
- **`markdown-replace`.** A matched file section, subsections included, becomes the fragment section: the file's
  heading line stays, the fragment's text and subsections follow. The fragment's subsections are not matched on
  their own. A fragment section with no match is added as in `markdown-merge`. A replaced section swallows edits
  planned inside it (`handler-pitfalls.md`).
- **Both.** Text before the fragment's first heading goes to the end of the file. Everything outside the edits stays
  byte-identical. The fragment is first written in the file's line ending (its first line break's; a file with none
  takes the fragment's); inserted blocks end with a line break. A lone `\r` is no line break: a CRLF break after one
  adds only `\n`. A leading BOM stays first. `replace` keeps the fragment's bytes.
- **Other merge types.** `replace` and `skip-if-exists` act on the whole text like the text handler. Any other
  (`append`, `prepend`, `toml-merge` ...) returns `HandlerError::UnsupportedMergeType`. An existing file or fragment
  that is not UTF-8 leaves the file unchanged under both Markdown merge types and returns a
  `WarningKind::Unreadable { source, problem: NotUtf8Text }` warning, never an `append` (ADR-011); why a warning:
  `toml.md`.
- **To append to some sections and replace others,** a template applies two fragments to the same target in order
  (a `markdown-merge` one, then a `markdown-replace` one).
- **Update (`merge`).** When base, ours and theirs have the same headings in the same places (path of levels and
  titles), each section merges on its own with the line-based 3-way merge, so edits in neighbouring sections never
  touch and a conflict stays in its section. Otherwise (a heading was added, removed, renamed or moved) the whole text
  merges line by line.

- **Rule (ADR-006):** formatting is preserved; only what must change changes.
- **Rule (ADR-006):** golden vectors in `tests/vectors/markdown/` (operations `combine-markdown`,
  `three-way-merge-markdown`).

Edge shapes and the edit-plan guard: `handler-pitfalls.md`.
