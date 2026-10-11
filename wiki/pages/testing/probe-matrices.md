---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/formats/**]
reviewed: 2026-10-11
---
# Probe matrices for handlers

Shapes that find what single cases miss. Each runs in a throwaway probe crate (`../development/working-in-worktrees.md`)
in under a minute. Path inputs: `library-path-probes.md`; rendering features: `../core/rendering/README.md`.

## Line endings (text and Markdown)
- Files: CRLF, LF, mixed (both orders), no final break, one line, empty, BOM with CRLF, a lone `\r` mid-file and at the
  end. Fragments: LF, CRLF, mixed, no break, empty, lone `\r` at the end. Run every merge type over the matrix.
- Flag: a mixed result from a non-mixed file, `\r\r`, the file's prefix (append) or suffix (prepend) changed,
  `replace` or `skip-if-exists` not byte-exact.
- To split regressions from old behaviour, build the base commit's sources (`git archive <base> crates Cargo.toml
  Cargo.lock | tar -x`) into a second probe and diff both outputs.
- A lone `\r` at the end of a block is no line break for `LineEnding`: joining it with a CRLF separator writes
  `\r\r\n` (text prepend and append, Markdown compose).
- The Markdown edit plan composes each edit's leading break against the untouched text, so several edits at one
  offset (end of a file without a final break) each add it. Probe a lone-`\r` file with a two-section fragment.
- Known, not line endings: Markdown merge adds an extra blank line after a file without a final break and drops the
  blank line between sections in an empty file (proposed: markdown-merge-blank-lines-at-file-edges).

## Unreadable content
- Loop `[None, each format merge type, replace, skip-if-exists, one unsupported type]` x `[bad existing, bad
  fragment]`; print whether the content equals `existing` and each warning's `Display`. Bad inputs: TOML
  `"[a\nx = 1\n"` (unclosed header), a Latin-1 `0xE9` byte, the same byte in Markdown with a BOM and CRLF.
- Expected: `replace` writes the bytes; `skip-if-exists` says "already exists"; unsupported types return
  `HandlerError`; no other merge type changes the file. `FormatHandler::merge` takes `&str`, so non-UTF-8 never
  reaches a 3-way update, and invalid TOML there gives a line-based conflict.
