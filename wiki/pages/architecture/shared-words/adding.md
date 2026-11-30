---
covers: [crates/core/src/words/fixed_words.rs, crates/core/src/words.rs, crates/server/tests/contract/words.rs, crates/server/tests/contract/words/**, crates/core/src/resolve/written.rs]
reviewed: 2026-11-30
---
# Adding a word list

How an enum's words are listed once, in the core, and kept equal to the contract and the web types.

A word list holds every word an enum's `name()` gives; a test compares it with the contract's enum and the web type.
1. Core: write the enum's `impl` with its `name()` inside `fixed_words! { }` (`crates/core/src/words/fixed_words.rs`).
   It adds `<Enum>::WORDS`, read from the arms of the `match`: a new variant stops the build until it has an arm, and
   the arm's word is in the list. Copy `UpdateChange` (`Copy`, `self`) or `LayerPin` (variants with data, `&self`). No
   core test is needed.
2. Test: one in `crates/server/tests/contract/words.rs` compares `<Enum>::WORDS` with the contract and the web type;
   copy the `Warning` test. The file's header names the readers for an enum written in place and for a `oneOf`.
3. Never: a `_` arm in a `name()`, a list written beside a `match` or read from it by place, an arm that is not
   `pattern => "word",`, a changed receiver (callers pass `name` as a function).

A list narrower than its enum: a resolution never skips, so `ResolutionReview.change` is compared with
`RESOLUTION_CHANGES` (`crates/core/src/resolve/written.rs`), a list of `ChangeKind` beside `change_of`, held to it by
`written/tests.rs`. The marks are older: `CodeRisk::ALL` and its test (`words/tests.rs`).

After the change run `grep -rn "<word>" crates tests docs web` and compare with a finished case
(`../../development/rust-workspace.md`, "Adding a variant, field or kind"). Put each file in the task's `scope:`.
