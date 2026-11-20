---
covers: [crates/core/src/markdown/lines.rs]
reviewed: 2026-10-31
---
# What pulldown-cmark takes as YAML front matter

Probed on pulldown-cmark 0.13; the handler asks the parser (`strip_front_matter`, `README.md`). With
`Options::ENABLE_YAML_STYLE_METADATA_BLOCKS`, look at the first event:
- `Start(MetadataBlock)` ends just after the closing `---` or `...` and its trailing spaces, before the line break
  (LF or CRLF), so skipping "the rest of that line" removes exactly the closer line.
- The block's end is never at a line start, so "skip to the next line" from it has no "already at a line start" case.
  A closer at end of input (with or without a final break) leaves an empty body; with a BOM stripped first, LF and
  CRLF files give the same body.
- Recognised: trailing spaces on opener or closer, a `...` closer, CRLF, and blank lines before the opener (so "at the
  very start" is not exact).
- Not recognised (first event is `Rule`): `---` followed by a blank line, an unclosed `---`, an indented opener, a
  `----` closer (a setext heading), a tab after the closer, an empty or blank-only block, lone-`\r` line endings;
  text before the opener makes a paragraph. `--- trailing` is no closer: the block
  runs on to the next real closer and swallows the lines between.
- A BOM is not skipped by the parser; callers strip it first.

Probing it: `../../../testing/method/probe-matrices.md`.
