---
covers: [tests/vectors/**, crates/core/tests/vectors/**]
reviewed: 2026-11-10
---
# Golden vector runner

The `vectors` test runs every case under `tests/vectors/` and reports failures by folder; layout of a case: `README.md`.

## Runner
- `crates/core/tests/vectors/` is one integration test target (`vectors`), run by `scripts/test.sh`. It is a single
  test that runs every case and lists each failing case by folder name with expected and actual output. A normal
  run shows only failing cases by name; `scripts/test.sh -- --nocapture` also prints `vector <format>/<case> ... ok`
  for every case. Unknown keys in `operation` fail the case.
- `operations.rs` maps `operation:` to calls into the core: `combine-text`,
  `combine-whole-file`, `combine-markdown`, `combine-toml`, `combine-json` (inputs `existing`, `fragment`;
  optional `merge-type:`) and `three-way-merge`, `three-way-merge-markdown`, `three-way-merge-toml`,
  `three-way-merge-json` (inputs `base`, `ours`, `theirs`); `restore-markdown` and `restore-json`, the
  unapply's restore (`base` the render, `ours` the file on disk, `theirs` the original;
  `../../core/formats/markdown/restore.md`, `../../core/formats/json/restore.md`). Rendering: `render-opted-in` and
  `render-not-opted-in` (input `fragment`; optional `variables` and `project-values`, each `name=value` lines; cases
  in `tests/vectors/rendering/`). A new format adds its operations there. Warnings are not part of a case output;
  handler unit tests cover them.
- Case files are read as bytes and compared byte for byte, so binary and CRLF cases work. `combine-*` operations
  pass the bytes to the handler untouched; `three-way-merge*` inputs must be UTF-8 (the merge works on text).
  `byte_diff.rs` words a failure: UTF-8 outputs are shown as text as before; if either side is not UTF-8 the report
  gives the first differing byte offset, both lengths and a short hex window, never raw binary.
- `.gitattributes` marks `tests/vectors/**` as `-text` (git never converts line endings) and folders named
  `binary-*` as `binary` (no text diff). Name a binary case folder `binary-<what>` so this applies; its `operation`
  file stays a readable text diff. A new case file in a CRLF case needs no extra step.
- `self_check.rs` tests the harness with cases built in a temporary folder. Real cases live in
  `tests/vectors/text/`, `whole-file/`, `markdown/`, `toml/` and `json/` (`toml/` and `json/` each with a
  `replace` and a `skip-if-exists` case); binary ones are `whole-file/binary-*` (a PNG for `replace`,
  `skip-if-exists` and no merge type), the CRLF one `text/append-crlf-keeps-line-endings`.
