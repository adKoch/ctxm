---
covers: [crates/core/**, tests/vectors/markdown/**]
reviewed: 2026-10-11
---
# Markdown handler

Approved design (ADR-006, ADR-003, ADR-004); built in `crates/core/src/markdown/` (`MarkdownHandler`). Unit of merge:
the heading section (a heading and its text up to the next heading).

> TSK-005 replaces this with merge types (ADR-011); the description below is the milestone-1 code.
- **Rule (ADR-011):** the Markdown merge types are `markdown-merge` (today's `section-merge`, the default) and
  `markdown-replace` (each fragment section replaces the matching file section with its subsections; new sections
  are added). The `<!-- ctxm:replace -->` marker is removed; its line is ordinary text.

- **Sections.** `pulldown-cmark` (no default features) finds top-level headings: a `#` line in a code fence, quote or
  list is text. ATX and setext headings count. YAML front matter is skipped, not merged: in the file it is not a
  heading, and a fragment's is dropped. A section's subsections are inside it. Titles compare with inner whitespace
  collapsed, case-sensitive, and also by heading level.
- **`section-merge`** (the default for an existing Markdown target, ADR-003). For each fragment section, from the top:
  - A file section with the same level and title (searched below the matched parent) gets the fragment's own text
    appended after its own text, before its first subsection. A list item joins a list that ends the section; other
    text is set apart by one blank line. Subsections merge the same way, recursively.
  - No match: the whole fragment section (with its subsections) is added at the end of its parent's text, or at the
    end of the file for a top-level one.
  - A fragment section whose first non-blank line after the heading is `<!-- ctxm:replace -->` replaces the file
    section's text and subsections; the file's heading line stays and the marker is not written (`REPLACE_MARKER`;
    only that one line is removed). The same line elsewhere (a code block, or inside a section that is added or
    replaced whole) is text; a subsection of a matched section that starts with it replaces its file section. A
    replaced section swallows edits planned inside it. The marker syntax is not yet an owner decision.
  - Text before the fragment's first heading goes to the end of the file. A file section takes part once per combine,
    so a repeated fragment section is added as a new one.
  - Everything outside the edits stays byte-identical. Inserted blocks use the file's line ending (CRLF if the text
    before the insert has one) and end with a line break. A leading BOM stays first.
- **Other strategies** (`append`, `prepend`, `replace`, `skip-if-exists`) act on the whole text like the text handler.
  Text that is not UTF-8 is appended unread.
- **Update (`merge`).** When base, ours and theirs have the same headings in the same places (path of levels and
  titles), each section merges on its own with the line-based 3-way merge, so edits in neighbouring sections never
  touch and a conflict stays in its section. Otherwise (a heading was added, removed, renamed or moved) the whole text
  merges line by line.

- **Rule (ADR-006):** formatting is preserved; only what must change changes.
- **Rule (ADR-006):** golden vectors in `tests/vectors/markdown/` (operations `combine-markdown`,
  `three-way-merge-markdown`).

Edge shapes and the edit-plan guard: `handler-pitfalls.md`.
