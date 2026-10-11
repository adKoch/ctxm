# Line-ending probes for text and Markdown handlers (TSK-006 review)

- A probe crate run over a matrix (files: CRLF, LF, mixed both orders, no final break, one line, empty, BOM+CRLF,
  lone `\r` mid and at end; fragments: LF, CRLF, mixed, no break, empty, lone `\r` at end) through every merge type
  takes under a minute and finds what single cases miss. Flag: mixed result from a non-mixed file, `\r\r`, prefix
  (append) or suffix (prepend) of the file changed, `replace`/`skip-if-exists` not byte-exact.
- Compare against `main` by `git archive <base> crates Cargo.toml Cargo.lock | tar -x` into `tmp-task/main-src` and
  a second probe pointing there; diff the two outputs to split regressions from pre-existing behaviour.
- A lone `\r` at the end of a block is not a line break for `LineEnding`; joining it with a CRLF separator writes
  `\r\r\n` (text prepend/append, Markdown compose).
- Pre-existing (not line-ending): Markdown merge adds an extra blank line after a file without a final break and
  drops the blank line between sections when the file is empty (proposed: markdown-merge-blank-lines-at-file-edges).
- Markdown `EditPlan` composes every edit's leading break against the untouched text, so several edits at one offset
  (end of a file without a final break) each add it: an extra blank line, or with a trailing lone `\r` in a CRLF
  file (after TSK-006 round 2) a bare `\n` line. Probe a lone-`\r` file with a two-section fragment.
