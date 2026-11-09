---
covers: [crates/core/src/json/**, tests/vectors/json/**]
reviewed: 2026-11-09
---
# JSON handler

The JSON handler (`crates/core/src/json/`, `JsonHandler`, ADR-020) merges a fragment into a `.json` file by key and
array entry, writing only what it adds or overrides. This page covers the combine on apply; the update is in
`update/`, the unapply in `restore.md`.

A target ending in `.json` (letter case ignored) gets this handler; plain JSON only, no `.jsonc` (ADR-020 §1). Its
merge types are `json-merge` (the default; the file's value stays where both have a key) and `json-override` (the
fragment's value wins); arrays take union in both (ADR-020 §3).

| Item | What it covers |
|---|---|
| `layout.md` | Where new entries go and how they are written; the parser |
| `update/` | The 3-way update per key and array entry, conflicts, the line-based fallback |
| `restore.md` | The unapply: the template's keys and entries out, the user's kept, clashes held |

## Combine (`json-merge`, `json-override`)
- Objects merge by key, all the way down. A key both have whose values are not both objects or both arrays is a
  clash: `json-merge` leaves it, `json-override` writes the fragment's value in its place (a value of another kind
  replaces it as a whole).
- An array gets the fragment's entries it lacks, in the fragment's order and each once; nothing is removed or
  reordered. Entries compare as JSON values: key order, layout, string escapes (`"A"` is `"A"`) and number
  spelling (`1`, `1.0`, `10e-1`) do not count. Numbers compare as exact decimals, never as `f64`, whatever the
  size of the exponent (`number.rs` keeps it as digits). A lone `\u` surrogate in a string compares as U+FFFD, so
  two different ones are equal (`layout.md`).
- No merge type is `json-merge`. `replace` and `skip-if-exists` work as for other types; any other merge type is
  `HandlerError::UnsupportedMergeType` (`../merge-types.md`).
- **Invalid content.** A side that is not one valid JSON value (or not UTF-8) leaves the file unchanged with
  `WarningKind::Unreadable { source, problem: ContentProblem::InvalidJson }`: `<target>: the existing file is
  invalid JSON, left unchanged` (or `the fragment`); words `existing-invalid-json`, `fragment-invalid-json`. As for
  TOML (`../toml/README.md`) it is a warning, not an error, so a batch goes on.
- A side with only whitespace has nothing in it: an empty fragment leaves the file byte for byte; an empty file
  takes the fragment, its line breaks in the file's ending.
- A byte-order mark: the file's stays first; the fragment's is dropped (ADR-014).

Cases: `tests/vectors/json/` (operation `combine-json`), `replace` and `skip-if-exists` among them.
