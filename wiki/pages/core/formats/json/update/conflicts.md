---
covers: [crates/core/src/json/update/conflict.rs, crates/core/src/json/update/fallback.rs, crates/core/src/merge/whole_file_conflict.rs, crates/core/src/json/update/mod.rs, tests/vectors/json/update-*]
reviewed: 2026-11-10
---
# JSON update conflicts

A key changed differently on both sides is marked at that key in the file, or, when no whole lines show it, the
whole file merges by lines (ADR-004, ADR-020 §5).

## Marked per key
The lines of the file's member (from its key's line start to its value's line break, comma included) give way to
the markers of `../../line-merge/conflict-markers.md`: ours is those lines byte for byte; original and theirs are
the member as that side wrote it (key to end of value), at the file's indentation, with the file's comma, every
break in the file's line ending. Markers end in the file's line ending.

A side without the key has an empty section, except when the member is its object's last (no comma of its own):
then the block also takes in the member before it, every section starts with that member, and a section without
the key keeps it without its comma (TSK-106 review). So keeping any one section and deleting the markers leaves
valid JSON. Unit test: `keeping_any_one_section_leaves_valid_json`.

An array entry both sides replaced differently (`README.md`) is marked the same way at the member that holds the
array: each section is the whole array as that side wrote it, so keeping one keeps one version of the entry (vector
`update-array-entry-replaced-differently-is-conflict`, the owner's Stop-hook case). A root array has no member, so
the whole file merges by lines and stays a conflict (below).

## Line-based fallback
The whole file merges line by line (`merge::merge_lines`, `../../line-merge/README.md`) instead when:
- a side is not one JSON value or holds only whitespace, or the roots differ in kind;
- a conflicting member shares a line with another entry (an object on one line);
- the conflicting member, or the member before it, has its comma on a later line (at the start of the next line,
  or on a line of its own): a section without the member would leave that comma stray (TSK-113); a file with its
  commas at the end of member lines is not affected;
- the file removed a key the new render changed (no lines of the file show it);
- two edits overlap (a conflict on the last entry of an object that also gets a new key).

An update is never refused. Unit test: `a_conflict_whose_comma_is_on_a_later_line_is_merged_by_lines`; vector
`update-comma-on-later-line-falls-back-to-lines`.

## A conflict found per key stays a conflict
The line merge can come out clean where the per-key merge saw a conflict, dropping a side's deletion
(`../../pitfalls/handler-pitfalls.md`, `diffy`). So when any conflict was found (marked or not) and the whole file
merges by lines (`update/fallback.rs`, the shared `merge::conflicted_by_lines` of TSK-121,
`merge/whole_file_conflict.rs`), a clean line merge is not used: the whole file becomes one conflict, the three whole
texts between the markers, ours byte for byte; a side without a final line break gets the file's line ending before
the next marker (ADR-004, TSK-115). A conflicted line merge is kept as it is; with no conflict found, the line merge
decides alone. Unit test: `a_conflict_found_per_key_never_ends_clean_by_lines`; vector
`update-unmarkable-conflict-is-a-whole-file-conflict`.
