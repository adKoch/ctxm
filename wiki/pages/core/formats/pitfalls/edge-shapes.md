---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/toml/**, crates/core/src/json/**, tests/vectors/**]
reviewed: 2026-10-31
---
# Edge shapes every handler must survive

What reviews of the handlers found, as inputs (the ways handlers broke: `handler-pitfalls.md`).

- CRLF files, a BOM, no final line break, empty file or fragment. A merge that adds nothing returns the file byte for
  byte, also for files empty in substance (`"\n"`, `"\r\n"`). A fragment starting with a BOM: check it never reaches
  the middle of the file (stripped before merging, ADR-014; `../markdown/merge-and-replace.md`). The 3-way update
  needs the same: a handler overriding `merge` wraps it in `byte_order_mark::merge_unmarked` (TSK-038).
- A fragment with front matter, or a subsection that comes before its parent. A fragment that starts with a `---`
  horizontal rule is not front matter: ask the parser (`Options::ENABLE_YAML_STYLE_METADATA_BLOCKS`, first event is
  `Tag::MetadataBlock`) instead of scanning for the closing `---`, which dropped the text between two rules
  (`../markdown/front-matter.md`).
- A former replace-marker line anywhere (ordinary text since ADR-011).
- Duplicate headings, setext headings, trailing `#`s, headings inside quotes, HTML comments and indented code.
- Dotted keys, arrays of tables and inline tables in TOML.
- In JSON: a container written on one line or empty (`{}`, `[]`), a file on one line, tabs or 4 spaces, a key twice,
  equal values spelled differently (`1` and `1.0`, `"\u0041"` and `"A"`), a whitespace-only side (`../json/layout.md`).
- A conflict that cannot be shown per unit (a table or an array of tables): fall back to the line-based merge.

Cases worth having as vectors: `../../../testing/golden-vectors.md`;
input matrices: `../../../testing/method/probe-matrices.md`.
