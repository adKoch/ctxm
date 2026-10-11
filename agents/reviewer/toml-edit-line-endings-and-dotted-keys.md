# toml_edit 0.22: CRLF is lost, dotted keys need their path

Found in TSK-004 review (2026-10-11), verified with a probe crate against `ctxm-core`.
- `DocumentMut::parse` then `to_string()` writes every line ending as `\n`: a CRLF file comes back all LF, so a
  one-key combine rewrites every line. Any handler built on `toml_edit` has to restore the file's line ending itself.
- Inside a dotted table (`a.b = 1`, or `serde.workspace = true` under `[dependencies]`), the key name the merge sees
  is only the last segment (`b`). Text built from that name alone (conflict markers, messages) names the wrong key.
- `Item::to_string()` of a table renders its body (`k = 2`), of an array of tables an inline array; neither is a
  `key = value` line.
Candidate home: wiki/pages/core/formats/toml.md (or formats/README.md for the line-ending part).
