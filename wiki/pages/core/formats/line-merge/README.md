---
covers: [crates/core/src/merge/**, crates/core/src/byte_order_mark.rs, crates/core/src/handler.rs, tests/vectors/**]
reviewed: 2026-10-31
---
# The default update merge

The `FormatHandler::merge(base, ours, theirs)` default is a line-based 3-way merge (`diffy`, `merge::merge_lines`)
returning `MergeOutcome::Clean` or `Conflicted`; a conflict is marked diff3 style, every marker on its own line
(`conflict-markers.md`). The plain text and whole-file handlers use it (`../text-and-whole-file.md`); Markdown, TOML
and JSON override `merge` to merge their own unit, and fall back to it.
- **Byte-order mark (ADR-014, TSK-038):** every `merge` runs in `byte_order_mark::merge_unmarked`: the three merge
  without a leading BOM and the file's own (ours) goes back in front, also of a conflict. A render's BOM never
  reaches the file. An overriding `merge` wraps the same way. Vectors: `update-*-bom-*`; matrix: `merge/tests.rs`.
- `conflict-markers.md`: how the diff3 conflict markers are written, each on its own line.
- `marker-line-endings.md`: which line ending each handler gives its conflict markers.
