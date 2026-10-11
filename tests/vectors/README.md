# Golden vectors

Recorded inputs with their expected output, one folder per case: `tests/vectors/<format>/<case>/`
(`<format>` is for example `markdown`, `toml`, `text`). `scripts/test.sh` runs every case and reports it by
its folder name, such as `text/append-skips-duplicates`. Why vectors exist: `wiki/pages/testing/golden-vectors.md`.

## Files of a case
| File | Meaning |
|---|---|
| `operation` | Required. Lines of `key: value`: `operation:` names what to run, `strategy:` (optional) the merge strategy |
| input files | Every other file except the expected one. The operation reads them by name: `base`, `ours`, `theirs`, or `existing` and `fragment` |
| `expected` | The exact output of a clean result |
| `expected-conflict` | The exact output of a result with conflicts, markers included |

A case has exactly one of `expected` and `expected-conflict`. A conflict is expected by giving the case an
`expected-conflict` file instead of `expected`; the case fails when the operation merges cleanly, or when the
marked output differs. Files are compared byte for byte.

## Adding a case
Create the folder, add `operation`, the inputs and the expectation. The harness is
`crates/core/tests/vectors/`; the operation names it knows are in its `operations.rs`.
