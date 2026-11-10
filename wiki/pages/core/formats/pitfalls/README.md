---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/toml/**, crates/core/src/json/**, tests/vectors/**]
reviewed: 2026-11-10
---
# Handler pitfalls

The ways the format handlers broke ADR-006's "an apply changes only what it must",
and the inputs every handler must survive.

- `handler-pitfalls.md`: line endings, BOM, `diffy` alignment, clean line merges that drop a deletion,
  `toml_edit` traps
- `edit-plan-pitfalls.md`: offset-based edit plans, overlapping edits, Markdown plan composition
- `edge-shapes.md`: the inputs every handler must survive: CRLF, BOM, empty, front matter, headings, TOML keys
