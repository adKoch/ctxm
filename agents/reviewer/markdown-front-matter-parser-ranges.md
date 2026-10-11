# pulldown-cmark 0.13 YAML metadata block: what counts and where it ends

Probed in TSK-008 review (2026-10-11), `Options::ENABLE_YAML_STYLE_METADATA_BLOCKS`, first event of the text:

- `Start(MetadataBlock)` range ends just after the closing `---`/`...` and its trailing spaces, before the line
  break (LF or CRLF). Skipping "the rest of that line" removes exactly the closer line.
- Recognised: closer with trailing spaces, opener with trailing spaces, `...` closer, CRLF lines, leading blank
  lines before the opener (range starts at 1 for `"\n---\n..."`) — so "at the very start" is not exact.
- Not recognised (first event is `Rule`): `---` followed by a blank line, an unclosed `---`, an opener indented by
  spaces, a `----` closer (that becomes a setext heading). Text before the opener: a paragraph, no block.
- `--- trailing` is not a closer: the block runs on to the next real closer and swallows the lines between.
- A BOM is not skipped by the parser; callers strip it first (outline.rs, lines.rs).

Probe crate layout: `wiki/pages/development/working-in-worktrees.md` (worked first time, ~1 min build).
