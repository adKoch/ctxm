---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/json/**, crates/core/src/toml/**, crates/core/src/whole_file/**]
reviewed: 2026-11-20
---
# Format probes

Probes for the text merge types and the format handlers: byte-order marks, sections, JSON and TOML shapes.

| Item | What it covers |
|---|---|
| `bom-probes.md` | Byte-order-mark shapes and matrix for the text merge types |
| `section-merge-probes.md` | Heading edits to probe in section-aligned merges (Markdown update and unapply restore) |
| `json-probes.md` | Shapes to try on the JSON combine |
| `toml-triple-probes.md` | The random-triple probe for the TOML update, its source and findings |
