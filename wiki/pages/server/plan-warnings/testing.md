---
covers: [crates/server/tests/contract/clash_support.rs, crates/server/tests/contract/plan_clashes.rs, crates/server/tests/contract/plan_clashes_abuse.rs, crates/server/tests/contract/plan_clashes_guards.rs, crates/server/tests/contract/self_check.rs, crates/server/tests/contract/words.rs, crates/server/src/api/clashes/tests.rs, web/tests/client-clashes.test.ts]
reviewed: 2026-11-29
---
# Testing the plan warning

The tests a plan warning in a reply needs (`extending.md` step 3 onward; `README.md`). Each opens with the break it
catches.

- `clash_support.rs`: the library is the e2e crate's `two_versions_under_tools_of(&Clashing)`, which takes the clashing
  template's name, fragment and target, so a hostile case names its own; `side_by_side` (no remedy, both replies),
  `python_held_godot_drafted` (a remedy), `lose_newest_python` (a release that lists and cannot be opened, through
  `release_tags::lose_release_tree`: the unread state); `PLAN_REPLIES`, `asked` and `answered` (home and library
  unchanged), both on a server the test starts once, `porcelain_clash` and `status_clashes` (the `clash` records, as the
  CLI prints them). A new reply joins `PLAN_REPLIES`.
- `plan_clashes.rs`: both replies against `ctxm status`'s `clash` record, the remedy, a commit pin, no clash after an
  update that removes it, unread beside the plan identifier the CLI prints, with none of the store's words.
- `plan_clashes_abuse.rs`: markup, quotes, an invisible space and 4 KB of path as labels; a bidi override refused
  before any plan; a denylisted target named without content. That case looks for `CONTENT_MARK`: every clashing
  fragment is one line built from it, so any line of the content that leaks holds it. The control reply, on a
  target that is not denylisted, must show it: that assertion is what ties the mark to the fixture's text, and it
  fails if the text stops holding the mark.
- `plan_clashes_guards.rs`: no token, a foreign `Host` or `Origin`; a new reply needs its own case there, which
  `PLAN_REPLIES` alone does not give.
- `scripts/check-api.sh` validates the new examples against the `oneOf`.
- `self_check.rs`: the contract check refuses a reason beside `unread`, an undeclared field, word or state.
- `words.rs`: the core's `pin_words()` and `clash_state_words()` against the discriminators of `PlanClashes` and
  `ClashPin`, and the `state` and `kind` tags of the web unions of the same names (`clash-types.ts`), which `pinWords`
  switches on (`kind`, without a default); the screens read `state` with an else branch (`ClashWarning.svelte`), so a
  new state is added there by hand. The core builds each list from a `match` over its enum, so a new variant stops the
  build there until it has a word and a place in the list.
- `clashes/tests.rs`: the mapping alone, with the control and bidi characters no library can hold;
  `web/tests/client-clashes.test.ts`: the client against the stub.

