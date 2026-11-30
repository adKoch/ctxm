# 7D r1 nits
Proposed by: inspector, task `REQ-010-7D-enum-words` r1 (0 blocking).

Main: the three resolution files outside the scope line are accepted (decision 1 needs them).
- `crates/core/src/words/fixed_words.rs:20`: a catch-all arm (`_ =>`, a bare binding) defeats the guard; the rule is prose only
- `fixed_words.rs:1-3, 28`: the list can hold a word twice; the tests collect into sets
- `words/warning.rs:12-42`: `WarningKind::name` at the 30-line hard limit
- `resolve/written/tests.rs:10-22`: the resolution list is guarded by a test over six hand-listed shapes, not by the build
- `words/clash.rs:8-32`: `WORDS` now pub; `pin_words()`, `clash_state_words()` only rename them (see `7d-follow-ups`)
- `words/clash/tests.rs:46-71`: the break these tests name can no longer happen except by a catch-all
- `words/web_types.rs:54`: the property reader breaks when the formatter wraps the union
- `shared-words.md:36-49`: the guide leaves out the macro's visibility, the `use` line, and lists outside `words/` (e.g. `MergeType`, the API error words, `docs/api/openapi.yaml:2438`)
- stale pointers to `words.rs` in `crates/core/src/library/status/warning.rs:10`, `crates/core/src/status/versions/warning.rs:8`
- `///` vs `//` `catches:` lines
- rustfmt may not format the bodies inside `fixed_words! { … }`
- Proposed: decide whether the API's other fixed-word lists (`change: [created, changed, unchanged]`, `Library.origin`, `CliExit.meaning`, the error words) get a words test
