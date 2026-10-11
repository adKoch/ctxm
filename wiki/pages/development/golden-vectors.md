---
covers: [tests/vectors/**, crates/core/tests/vectors/**]
reviewed: 2026-10-11
---
# Golden vector layout

A golden vector is a recorded input with its expected output, kept as files. Why they exist and when they are
required: `../testing/golden-vectors.md`. The file reference for authors is `tests/vectors/README.md`.

## Layout
- One folder per format: `tests/vectors/<format>/` (ADR-001, ADR-006), for example `markdown`, `toml`, `text`.
- One folder per case inside it: `tests/vectors/<format>/<case>/`, reported as `<format>/<case>`.
- Case files: `operation` (`key: value` lines: `operation:`, optional `strategy:`), the input files read by name
  (`base`, `ours`, `theirs`, or `existing`, `fragment`), and exactly one of `expected` (clean output) or
  `expected-conflict` (output with conflict markers). Comparison is byte for byte.

## Runner
- `crates/core/tests/vectors/` is one integration test target (`vectors`), run by `scripts/test.sh`. It is a single
  test that runs every case and lists each failing case by folder name with expected and actual output. A normal
  run shows only failing cases by name; `scripts/test.sh -- --nocapture` also prints `vector <format>/<case> ... ok`
  for every case. Unknown keys in `operation` fail the case.
- `operations.rs` maps `operation:` to code. It holds two placeholder operations (`placeholder-append`,
  `placeholder-three-way`) that prove the harness; the first format task replaces them with calls into the core.
- `self_check.rs` tests the harness with cases built in a temporary folder. There is no committed case until a
  format task adds one.

- **Rule (ADR-006):** every handler change comes with golden vectors in `tests/vectors/<format>/`.
- **Rule (ADR-001):** every merge change comes with golden vectors.
