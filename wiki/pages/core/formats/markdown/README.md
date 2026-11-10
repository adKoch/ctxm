---
covers: [crates/core/**, tests/vectors/markdown/**]
reviewed: 2026-10-11
---
# Markdown handler

Approved design (ADR-006, ADR-003, ADR-004, ADR-011); built in `crates/core/src/markdown/` (`MarkdownHandler`). Unit
of merge: the heading section (a heading and its text up to the next heading).

- **Rule (ADR-011):** the Markdown merge types are `markdown-merge` (the default) and `markdown-replace` (each
  fragment section replaces the matching file section with its subsections; new sections are added). No marker in
  the content selects behaviour: a `<!-- ctxm:replace -->` line is ordinary text.

| Item | What it covers |
|---|---|
| `merge-and-replace.md` | What `markdown-merge` and `markdown-replace` do, and the spacing of inserted text |
| `update.md` | The 3-way update, section by section |
| `restore.md` | The unapply's restore: the template's sections out, the user's edits next to them kept |
| `front-matter.md` | Which shapes pulldown-cmark takes as YAML front matter, which it does not |

- **Sections.** `pulldown-cmark` (no default features) finds top-level headings: a `#` line in a code fence, quote or
  list is text. ATX and setext headings count. YAML front matter is skipped, not merged: in the file it is not a
  heading, and a fragment's is dropped. The parser decides what front matter is (`strip_front_matter` in `lines.rs`
  reads its first event, `front-matter.md`): a closed `---` ... `---` (or `...`) block at the very start. A leading
  `---` rule without such a block is ordinary text and is kept. A section's subsections are inside it. Titles
  compare with inner whitespace collapsed, case-sensitive, and also by heading level.
- **Matching.** Both merge types look for a file section with the same level and title (searched below the matched
  parent). A file section takes part once per combine, so a repeated fragment section is added as a new one.
- **Other merge types.** `replace` and `skip-if-exists` act on the whole text like the text handler. Any other
  (`append`, `prepend`, `toml-merge` ...) returns `HandlerError::UnsupportedMergeType`. Non-UTF-8
  content leaves the file unchanged with an `Unreadable` warning (`../toml/README.md`), never an append.
- **To append to some sections and replace others,** a template applies two fragments to the same target in order
  (a `markdown-merge` one, then a `markdown-replace` one).

- **Rule (ADR-006):** formatting is preserved; only what must change changes.
- **Rule (ADR-006):** golden vectors in `tests/vectors/markdown/` (operations `combine-markdown`,
  `three-way-merge-markdown`).

Edge shapes: `../pitfalls/edge-shapes.md`; the edit-plan guard: `../pitfalls/handler-pitfalls.md`.
