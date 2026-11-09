---
covers: [crates/core/src/markdown/update.rs, tests/vectors/markdown/**]
reviewed: 2026-10-12
---
# Markdown update (3-way merge)

How the Markdown handler merges an update three ways, by section when the headings match and by line otherwise.

- **Update (`merge`).** When base, ours and theirs have the same headings in the same places (path of levels and
  titles), each section merges on its own with the line-based 3-way merge, so edits in neighbouring sections never
  touch and a conflict stays in its section. Otherwise (a heading was added, removed, renamed or moved) the whole text
  merges line by line.
- **Markers.** Only the last section can end without a line break; its conflict still gets every marker on its own
  line (`merge_lines`, `../line-merge/conflict-markers.md`).
- **Byte-order mark (ADR-014, TSK-038).** A leading BOM of base, ours or theirs never takes part in the merge: the
  three merge without it and the file's own BOM (ours) goes back in front, also of a conflict. A fragment's BOM in
  the base or the new render therefore never conflicts or reaches the middle of the file. Shared by every handler
  (`byte_order_mark::merge_unmarked`, see `../line-merge/README.md`).
- Vectors: `tests/vectors/markdown/update-*`, `three-way-merge-markdown`.
