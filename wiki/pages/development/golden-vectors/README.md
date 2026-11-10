---
covers: [tests/vectors/**, crates/core/tests/vectors/**]
reviewed: 2026-11-10
---
# Golden vector layout

A golden vector is a recorded input with its expected output, kept as files. Why they exist and when they are
required: `../../testing/golden-vectors.md`. The file reference for authors is `tests/vectors/README.md`.

## Layout
- One folder per format: `tests/vectors/<format>/` (ADR-001, ADR-006), for example `markdown`, `toml`, `text`.
- One folder per case inside it: `tests/vectors/<format>/<case>/`, reported as `<format>/<case>`.
- Case files: `operation` (`key: value` lines: `operation:`, optional `merge-type:`), the input files read by name
  (`base`, `ours`, `theirs`, or `existing`, `fragment`), and exactly one of `expected` (clean output) or
  `expected-conflict` (output with conflict markers). Comparison is byte for byte.
- **Rule (ADR-006):** every handler change comes with golden vectors in `tests/vectors/<format>/`.
- **Rule (ADR-001):** every merge change comes with golden vectors.

## Runner
The test target, its operations, byte comparison, `.gitattributes` and the harness self-check: `runner.md`.

## Checking failure reports and line endings
- Changing a test type from `String` to `Vec<u8>` changes its derived `Debug`: bytes print as a decimal list
  (`Merged([111, 110, 101, 13, 10])`), not as text, so a `{:?}` failure message becomes unreadable. Check by
  breaking one text case on purpose, not only a binary one.
- To check `.gitattributes` keeps CRLF and binary bytes, clone the branch with
  `git -c core.autocrlf=true clone --no-local -b <branch> <worktree> clone` (in `agents/<role>/tmp-task/`), run
  `git config core.autocrlf true` in the clone to avoid status noise, then `git ls-files --eol tests/vectors`.
  Break expected files there and run the `vectors` test as in `working-in-worktrees.md`.
- The host has no `python3`: `od -c <file> | head` shows a BOM (`357 273 277`) or `\r` in a vector file.
