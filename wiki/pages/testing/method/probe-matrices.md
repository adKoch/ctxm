---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/toml/**, crates/core/src/whole_file/**]
reviewed: 2026-10-12
---
# Probe matrices for handlers

Shapes that find what single cases miss. Each runs in a throwaway probe crate
(`../../development/git-work/worktrees.md`) in under a minute. Path inputs: `../library-probes/library-path-probes.md`,
`../library-probes/git-adapter-probes.md`; rendering features: `../../core/rendering/sandbox.md`.

## Line endings (text and Markdown)
- Files: CRLF, LF, mixed (both orders), no final break, one line, empty, BOM with CRLF, a lone `\r` mid-file and at the
  end. Fragments: LF, CRLF, mixed, no break, empty, lone `\r` at the end. Run every merge type over the matrix.
- BOM shapes and what to expect of them: `../probes/formats/bom-probes.md`.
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
What the parser takes as front matter and what it does not, shape by shape:
`../../core/formats/markdown/front-matter.md`.
