---
covers: [crates/core/src/markdown/restore/**, crates/core/src/unapply/restore.rs, tests/vectors/markdown/**]
reviewed: 2026-10-12
---
# Markdown restore (unapply)

Built in TSK-042 (ADR-016 decision 1). `MarkdownHandler::restore(rendered, current, original)` takes the template's
part out of a Markdown file and keeps the user's edits, also an edit right next to that part. The unapply calls it
(`unapply/restore.rs`) for a `.md`/`.markdown` file when the file on disk, the stored render and the original all
differ and are UTF-8; otherwise the update's `merge_file` decides (`../../history/plans/unapply-plan.md`). The
update's merge (`update.md`) is unchanged: there an edit next to a change still conflicts.

## Section by section (`restore/sections.rs`, `restore/parts.rs`)
- Each side is cut into parts: the preamble and each heading's own text (`update::chunks`). Parts line up by their
  path of headings and by which of the parts with that path they are (duplicate titles).
- A part only the render has is the template's added section: it goes, unless the user edited its text (conflict).
  A part only the original has (a `markdown-replace` took a subsection out) comes back. A part only the user has
  stays. A part the user deleted stays deleted, unless the template had changed it (conflict).
- Sections a side added keep the blank lines that side put before them, also where the template's section stood
  between. Both sides adding different sections at one place is a conflict.
- A part's lines up to its last non-blank one merge by lines; the blank lines after them merge as one value (the
  side that changed them wins, the user's when both did). That is why the blank line the apply put before an
  appended section goes with the section and never touches the user's last line.
- A last line without a line break gets one (the side's line ending; a lone `\r` gets `\n`) so it compares equal
  with the same line in the render; it comes off again when that side's choice wins and nothing follows.
- A side that moved sections (order differs) falls back to the line merge below on the whole text.

## The line merge (`restore/lines.rs`)
Like diff3, but two changes conflict only when they **overlap**: a shared base line, an insert strictly inside the
other's lines, or two different inserts at one point. A change that only touches another applies with it; at one
start an insert goes first. The changes come from `diffy::DiffOptions` with no context lines (each hunk is one change;
`HunkRange` is 1-based except an empty range, which names the line it follows).

## Byte-order mark and conflicts
The mark is merged as one value too (`three_way`): the original's comes back unless the user removed or added one. A
conflict's text is the update's marked line merge of the whole text; the unapply never writes it (`Keep(Conflict)`,
original held).

Vectors: `tests/vectors/markdown/unapply-*` (operation `restore-markdown`). Unit tests: `markdown/tests/restore.rs`,
`unapply/tests/markdown.rs`.

Probe used in TSK-042: for originals with LF/CRLF, a BOM, no final break, front matter and no headings, and every
fragment shape (new section, lines into a section, preamble, subsection, replace), edit, add a line before and after
each original line of the render: the restore must give the original with that edit, clean; an edit of a template
line must conflict or keep the edit.
