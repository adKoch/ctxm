# pulldown-cmark 0.13 metadata block offsets (TSK-023 review, 2026-10-11)

Probed with `Options::ENABLE_YAML_STYLE_METADATA_BLOCKS`, first event `Start(MetadataBlock)`:
- The block's range `end` is the end of the closer line's text (`---` or `...` plus trailing spaces), before its
  `\n` or `\r\n`; never at a line start. So "skip to the next line" from `end` never hits an "already at a line
  start" branch, and front-matter stripping is the same whether the helper returns the offset there or not.
- Not front matter: a tab after the closer (`---\t`), an empty block (`---\n---`), a blank-only block, a `----`
  closer, an unclosed block, and lone-`\r` line endings. The text then stays whole.
- `strip_front_matter` strips a BOM before parsing; with it, LF and CRLF files give the same body as without.
- A closer at end of input, with or without a final break or with trailing spaces, leaves an empty body.
