# 7D follow-ups
Proposed by: foundation-worker, task `REQ-010-7D-enum-words`.

- Put `CodeRisk` on `fixed_words!`, removing `CodeRisk::ALL` and its test `every_code_risk_is_listed_once_in_its_place` (needs a saved test deleted).
- Retire `mark_words()`, `pin_words()` and `clash_state_words()` for `<Enum>::WORDS` (touches `crates/core/src/lib.rs` and the saved tests that call them).
- Change the five `/// catches:` lines of the existing tests in `crates/server/tests/contract/words.rs` to `//`.
- Docs: when a `macro_rules!` is acceptable in the Rust code; `fixed_words!` is the first.
