---
covers: [crates/core/src/words.rs, crates/core/src/words/**, crates/server/tests/contract/words.rs, crates/core/src/merge_type.rs, docs/cli.md, docs/api/openapi.yaml, web/src/lib/api/**, web/stub/**, crates/server/src/api/refusal.rs]
reviewed: 2026-11-29
---
# Shared vocabulary

The fixed words that cross a boundary, where each is defined and every place that changes when one is added.

## The words
| Words | Defined in |
|---|---|
| Change kinds, update and unapply changes, kept reasons, code-risk marks, warning kinds, release-file changes, library warnings and how an unversioned template differs | `crates/core/src/words.rs`: a `name()` from a `match` on `ChangeKind`, `UpdateChange`, `UnapplyChange`, `KeptReason`, `CodeRisk`, `WarningKind`, `ReleaseChange`, `LibraryWarning`, `ChangeSinceLatest`; a new variant fails to compile until it has a word |
| A plan's clash words: how a clash names a pin (`version`, `commit`, `now`) and whether a plan's clashes were read (`read`, `unread`) | `crates/core/src/words/clash.rs`: `LayerPin::name()`, `PlanClashes::name()`, and the lists `pin_words()` and `clash_state_words()`, read from the arms of those `name()`s |
| Merge types (eleven, ADR-011, ADR-020) | `crates/core/src/merge_type.rs` (`../core/formats/merge-types.md`) |
| Porcelain record kinds and their fields | `crates/cli/src/porcelain*` (`../cli/output-and-exit-codes/porcelain.md`) |
| File states (`status`) | the core's status types, tones in `web/src/lib/ui/status.ts` |
| API error words | `crates/server/src/api/refusal.rs` |
| Exit codes (0 ok, 1 error, 2 conflicts left, 3 aborted) | `crates/cli/src/exit.rs`; the API reports them as `success`, `error`, `conflicts-left`, `aborted` |

## What changes with a new word
A word in `words.rs`, or a new merge type, goes into every row that lists it:
1. `docs/cli.md`, the porcelain tables (an e2e test compares only the exit codes with `--help`).
2. `docs/api/openapi.yaml`, the enum, and `docs/api/README.md` (`../server/api-contract.md`; a new field also moves the
   contract's minor version).
3. The web client's types in `web/src/lib/api/` (`MergeType`, `Warning`) and the editor's `MERGE_TYPES`
   (`web/src/lib/template-editor/draft.ts`).
4. The stub in `web/stub/` (`author-checks.ts` repeats the merge types), `web/tests/template-editor-json.test.ts` fails
   until the lists equal the contract's enum. `crates/server/tests/contract/words.rs` compares the core's lists
   (`mark_words()`, `pin_words()`, `clash_state_words()`, `WarningKind::WORDS`, `UpdateChange::WORDS`) with the
   contract and the web types (Adding a word list); a plan's pin words are the contract's `kind` consts of `ClashPin`,
   not an enum. `downgrade` (`Downgrade::name()`) is porcelain only: `docs/cli.md` lists it, no test compares it.
5. A new API error word: `refusal.rs`, the Errors table of `docs/api/README.md`, the stub, and the screen that shows it.
6. A new web screen kind: `../web-ui/screens/addresses/README.md`.

## Adding a word list
A word list is every word an enum's `name()` gives, for a test to compare with the contract's enum and the web type.
1. Core: write the enum's `impl` with its `name()` inside `fixed_words! { }` (`crates/core/src/words/fixed_words.rs`).
   It adds `<Enum>::WORDS`, read from the arms of the `match`: a new variant stops the build until it has an arm, and
   the arm's word is in the list. Copy `UpdateChange` (`words.rs`: `Copy`, `self`) or `LayerPin` (`words/clash.rs`:
   variants with data, `&self`). No core test is needed.
2. Test: one in `crates/server/tests/contract/words.rs` compares `<Enum>::WORDS` with `contract().words(…)` and
   `web_words(…)`; copy the `Warning` test (`discriminated_words` and `web_tags` for a `oneOf`, as the pins).
3. Never: a `_` arm in a `name()`, a list written beside a `match` or read from it by place, an arm that is not
   `pattern => "word",` (the macro refuses an inner `match`), a changed receiver (callers pass `name` as a function).

Not on this pattern: the marks keep `CodeRisk::ALL` and its test (`words/tests.rs`); file states have no list (their
`name()` is in `crates/core/src/status/mod.rs`), nor has `ChangeKind`; the contract's side of the change words is not
compared (listed in place on `ReviewedFile.change`; `Contract::words` reads named schemas only).

After the change run `grep -rn "<word>" crates tests docs web` and compare with a finished case
(`../development/rust-workspace.md`, "Adding a variant, field or kind"). Put each file in the task's `scope:`.
