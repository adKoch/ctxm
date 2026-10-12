---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/toml/**, crates/core/src/whole_file/**]
reviewed: 2026-10-12
---
# Probe matrices for handlers

Shapes that find what single cases miss. Each runs in a throwaway probe crate (`../development/working-in-worktrees.md`)
in under a minute. Path inputs: `library-path-probes.md`, `git-adapter-probes.md`; rendering features:
`../core/rendering/README.md`.

## Line endings (text and Markdown)
- Files: CRLF, LF, mixed (both orders), no final break, one line, empty, BOM with CRLF, a lone `\r` mid-file and at the
  end. Fragments: LF, CRLF, mixed, no break, empty, lone `\r` at the end. Run every merge type over the matrix.
- BOM shapes (ADR-014): fragments `"\u{feff}## A\ny\n"`, `"\u{feff}"` alone, and a BOM file with a BOM fragment; check
  with `od -c` that one BOM at most sits at offset 0 and none after it. Whole-file/text `replace` keeps the
  fragment's BOM; a `prepend` onto a BOM file keeps the file's BOM first, and `append-unique` of a BOM line onto a BOM
  file adds nothing. More BOM probes: `probes/bom-probes.md`.
- Flag: a mixed result from a non-mixed file, `\r\r`, the file's prefix (append) or suffix (prepend) changed,
  `replace` or `skip-if-exists` not byte-exact.
- To split regressions from old behaviour, build the base commit's sources (`git archive <base> crates Cargo.toml
  Cargo.lock | tar -x`) into a second probe and diff both outputs.
- A lone `\r` at the end of a block is no line break for `LineEnding`: joining it with a CRLF separator writes
  `\r\r\n` (text prepend and append, Markdown compose).
- The Markdown edit plan composes each edit's leading break and blank line against the output before it (TSK-024),
  so several edits at one offset do not repeat them. Still probe a lone-`\r` file, a file without a final break, a
  one-line file and an empty file with a two-section fragment (vectors `merge-into-*`).

## Unreadable content
- Loop `[None, each format merge type, replace, skip-if-exists, one unsupported type]` x `[bad existing, bad
  fragment]`; print whether the content equals `existing` and each warning's `Display`. Bad inputs: TOML
  `"[a\nx = 1\n"` (unclosed header), a Latin-1 `0xE9` byte, the same byte in Markdown with a BOM and CRLF.
- Expected: `replace` writes the bytes; `skip-if-exists` says "already exists"; unsupported types return
  `HandlerError`; no other merge type changes the file. `FormatHandler::merge` takes `&str`, so non-UTF-8 never
  reaches a 3-way update, and invalid TOML there gives a line-based conflict.

## Markdown YAML front matter (pulldown-cmark 0.13)
With `Options::ENABLE_YAML_STYLE_METADATA_BLOCKS`, look at the first event:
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
