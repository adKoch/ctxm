---
covers: [crates/core/src/markdown/update.rs, tests/vectors/markdown/**]
reviewed: 2026-10-11
---
# Markdown update (3-way merge)

- **Update (`merge`).** When base, ours and theirs have the same headings in the same places (path of levels and
  titles), each section merges on its own with the line-based 3-way merge, so edits in neighbouring sections never
  touch and a conflict stays in its section. Otherwise (a heading was added, removed, renamed or moved) the whole text
  merges line by line.
- Vectors: `tests/vectors/markdown/update-*`, `three-way-merge-markdown`.
