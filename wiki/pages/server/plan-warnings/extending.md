---
covers: [crates/server/src/api/incoming/clashes.rs, crates/server/tests/contract/clash_support.rs, crates/server/tests/contract/plan_clashes.rs, crates/server/tests/contract/plan_clashes_abuse.rs, crates/server/tests/contract/plan_clashes_guards.rs, crates/server/tests/contract/self_check.rs, crates/server/tests/contract/words.rs, web/stub/clash-cases.ts, web/tests/client-clashes.test.ts]
reviewed: 2026-11-28
---
# Adding a plan warning to a reply

How to carry another warning of a project's plan across the API, or the clash warning into another reply, and what must stay (`README.md`).

## Steps
1. **Core first.** The plan carries the warning as a type that says "found", "none" and "not read" apart
   (`PlanClashes`); the server never computes one. A fixed word gets a `name()` in the core's `words.rs`.
2. **Contract.** One required field on each reply, `oneOf` over a `state` word: `read` with the list, `unread`
   alone. Names and paths are `Label`s; a fixed word is an `enum` schema of its own. Add an example with the
   warning and one unread per operation, say "since" in the descriptions, and move the minor version unless the
   release's bump is still unreleased (`../api-contract.md`).
3. **Server.** One module beside `incoming/clashes.rs`: an enum with `#[serde(tag = "state")]` and `of(&core
   type)`, one small struct per schema, each with its own `of`. The `Unread` arm drops the error. Unit tests in
   `<module>/tests.rs`.
4. **Replies.** Add the field and the one call (`Clashes::of(self.plan.clashes())`) to each reply's struct.
5. **Client and stub.** A types file in `web/src/lib/api/` (the union, so "unread" has no list to read), the field
   on the reply types, a cases file in `web/stub/` reading the contract's examples, and a switch on `StubProjects`
   for the unread state.
6. **Docs.** `docs/api/README.md` (its paragraph; the Denylist table for a warning naming a path), this folder.

## Worked example: `getDraftPreview`
`getIncoming` was the first reply; the draft's preview followed the steps. `DraftPreview::clashes` was there (1);
`DraftPreview` got `clashes` with the same `$ref`, the `twoVersions` example (a remedy, and a commit against a
version) and `clashesUnread` (2); nothing new in the server module (3); `draft.rs` got the field and
`Clashes::of(&preview.clashes)` (4); `DraftPreview` in `draft-types.ts` got `clashes: PlanClashes`, and `StubClashes`
its `draft` half (5). A third reply (a status with version facts) repeats 2, 4 and 5.

## Testing
- `clash_support.rs`: `two_versions_library(&Clashing)` takes the clashing template's name, fragment and target, so
  a hostile case names its own; `side_by_side` (no remedy, both replies), `python_held_godot_drafted` (a remedy),
  `lose_newest_python` (a release that lists and cannot be opened: the unread state); `PLAN_REPLIES`, `asked` and
  `answered` (home and library unchanged). A new reply joins `PLAN_REPLIES`.
- `plan_clashes.rs`: both replies against `ctxm status`'s `clash` record (`porcelain_clash`), the remedy, a commit
  pin, no clash after an update that removes it, unread beside the plan identifier the CLI prints, with none of the store's words.
- `plan_clashes_abuse.rs`: markup, quotes, an invisible space and 4 KB of path as labels; a bidi override refused
  before any plan; a denylisted target named without content.
- `plan_clashes_guards.rs`: no token, a foreign `Host` or `Origin`.
- `self_check.rs`: the contract check refuses a reason beside `unread`, an undeclared field, word or state.
- `words.rs`: `core_pin_words` names every `LayerPin` variant in a `match`; a new pin does not compile until listed.
- `incoming/clashes/tests.rs`: the mapping alone, with the control and bidi characters no library can hold;
  `web/tests/client-clashes.test.ts`: the client against the stub.

## What must not change
- "Not read" is never "none": no boolean beside a list, no empty list for `unread`.
- `unread` carries nothing: no reason, no message, no path.
- The warning never changes the status, the plan or its identifier, and never refuses a reply.
- The server maps: it filters, sorts and words nothing, and no warning is found outside the core.
- A name or path from a library file is a `Label`; no content travels in a warning.
