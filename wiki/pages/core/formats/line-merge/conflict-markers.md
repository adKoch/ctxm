---
covers: [crates/core/src/merge/**, crates/core/src/handler.rs, crates/core/src/resolve/markers.rs]
reviewed: 2026-11-10
---
# Conflict markers

Every handler's `merge` falls back to the line-based 3-way merge of `diffy` 0.4.2 (ADR-009) and writes a conflict
diff3 style (`../../history/plans/update/README.md`). `ctxm resolve` refuses a file while a marker is left
(`../../history/resolve.md`).

## Shape
```
<<<<<<< ours
b
||||||| original
c
=======
d
>>>>>>> theirs
```
Every marker is a whole line (TSK-041), for every handler; TOML's per-key block is built whole lines too.
Every marker ends in the file's line ending (TSK-048, ADR-006): the style of the first line break of the whole file
(ours), `\n` when it has none; a mixed file whose first break is `\n` keeps `\n` markers. TOML's per-key block too
(TSK-050).

## The glued-marker trap of `diffy`
`diffy` appends `||||||| original`, `=======` and `>>>>>>> theirs` straight after the previous side's text, so a
side whose last line has no final newline shares its line with the marker: `diffy::merge("a\nc", "a\nb", "a\nd")`
gives `"a\n<<<<<<< ours\nb||||||| original\nc=======\nd>>>>>>> theirs\n"`. `diffy` exposes no hook for this.

`diffy` also ends every marker in `\n`. `merge::merge_lines` therefore re-runs a conflicting merge with every line
tagged by one of two private-use characters none of the three texts holds: `kept` before each `\n`, and `added`
plus `\n` after a last line without one. Lines compare equal exactly as before, so the hunks are the same. In the
output a line without a tag is a marker: its `\n` becomes the file's line ending. `kept` goes (the side's own break
stays, `\r` included); `added` before a marker becomes the file's line ending, and `added` ending the whole text (a
shared last line) is dropped, so `"a\nz"`-shaped files keep no final newline. Clean merges are untouched.
- The inserted line break is the file's line ending (`\r\n` in a CRLF file, `\n` after a lone `\r`).
- Each side's text is otherwise byte for byte its own; removing the markers leaves it plus at most that break.
- Marker endings of each handler's own conflict block (TOML, JSON, Markdown): `marker-line-endings.md`.

## Whole-file conflict
A per-key update (JSON, TOML) that found a conflict it could not mark calls `merge::conflicted_by_lines`
(`merge/whole_file_conflict.rs`, TSK-121): a clean line merge would hide the conflict, so it becomes one block of the
three whole texts in this shape, ours byte for byte, markers in the file's line ending, a side without a final break
given one before the next marker; a conflicted line merge is kept. One copy for both updates: change it there only.
Unit tests: `merge/tests.rs` (`a_clean_line_merge_of_a_conflict_found_per_key_is_a_whole_file_conflict`,
`a_conflicted_line_merge_of_a_conflict_found_per_key_is_kept`).

## What detection relies on
`resolve` finds `<<<<<<< ours` as a whole line and the other two markers as a line **ending** with them, so files
marked before TSK-041 are still seen. `=======` is never searched for: a whole line of it is also a Markdown setext
underline.

## Probing
Matrix: ours, base and theirs, each with and without a final newline, for every handler
(`crates/core/src/merge/tests/markers_on_own_lines.rs`, every row in LF and in CRLF, plus BOM rows; Markdown rows
need a section that loses its only break). Check the bytes of each side around the markers
(`../pitfalls/handler-pitfalls.md`).
Vectors: `tests/vectors/*/update-*without-final-break*`, `*/update-crlf-*`, `*/update-*mixed-file*`.
When reviewing a merge change, check that existing vectors are only added to:
`git diff --name-status main...<ref> -- tests/vectors | grep -v ^A` should be empty.
