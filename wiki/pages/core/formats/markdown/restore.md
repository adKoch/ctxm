---
covers: [crates/core/src/markdown/restore/**, crates/core/src/unapply/restore.rs, tests/vectors/markdown/**]
reviewed: 2026-10-12
---
# Markdown restore (unapply)

Built in TSK-042 (ADR-016 decision 1). `MarkdownHandler::restore(rendered, current, original)` takes the template's
part out of a Markdown file and keeps the user's edits, also one right next to that part. The unapply calls it
(`unapply/restore.rs`) for a `.md`/`.markdown` file when disk, render and original all differ and are UTF-8;
otherwise `merge_file` decides (`../../history/plans/unapply-plan.md`). The update's merge (`update.md`) is
unchanged: there an edit next to a change still conflicts.

## Section by section (`restore/sections.rs`, `restore/parts.rs`)
- Each side is cut into parts: the preamble and each heading's own text (`update::chunks`), lined up by path of
  headings and occurrence (duplicate titles).
- A part only the render has is the template's section: it goes, unless the user edited it (conflict). A part only
  the original has (a `markdown-replace` took it out) comes back. A part only the user has stays.
- **A part the render has and the user's side lacks sends the whole text to the line merge.** Paths cannot tell a
  deleted section from a heading edit: renaming, re-levelling or deleting a heading line (or renaming a parent) moves
  its text to another path or into the part before, where the template's lines would survive as "the user's"
  (TSK-042 review, round 1). The line merge removes them, or conflicts on an edited template heading.
- Sections a side added keep the blank lines that side put before them. Both sides adding different sections at one
  place is a conflict. A side that moved sections falls back to the line merge as well.
- A part's lines up to its last non-blank one merge by lines; the blank lines after them merge as one value (the
  side that changed them wins, the user's when both did), so the blank line the apply put before an appended
  section goes with it and never touches the user's last line.
- A last line without a line break gets one (the side's ending; a lone `\r` gets `\n`) to compare equal with the
  render; it comes off again when that side's choice wins and nothing follows.

## The line merge (`restore/lines.rs`)
Like diff3, but two changes conflict only when they **overlap**: a shared base line, an insert strictly inside the
other's lines, or two different inserts at one point. A change that only touches another applies with it; at one
start an insert goes first. Changes come from `diffy::DiffOptions` with no context lines (`HunkRange` is 1-based
except an empty range, which names the line it follows).

## Byte-order mark and conflicts
The mark merges as one value too: the original's comes back unless the user removed or added one. A conflict's text
is the update's marked line merge; the unapply never writes it (`Keep(Conflict)`, original held).

**Known limit:** a user who moves the template's section above their own gets a clean result that keeps it (the
line merge sees the move as the user's insert; the update's merge does the same).

Vectors: `tests/vectors/markdown/unapply-*` (operation `restore-markdown`). Unit tests: `markdown/tests/restore.rs`,
`unapply/tests/markdown.rs`.

Probes (TSK-042): originals with LF/CRLF, a BOM, no final break, front matter, no headings, times every fragment
shape (section, lines into one, preamble, subsection, replace). Body: edit and add lines around each original line; a
clean result must be the original with that edit. **Headings:** rename, re-level and delete each heading line; a
clean result must be the original with that edit, and every template heading edit must conflict.
