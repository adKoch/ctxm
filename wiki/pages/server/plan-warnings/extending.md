---
covers: [crates/server/src/api/clashes.rs, web/stub/clash-cases.ts]
reviewed: 2026-11-29
---
# Adding a plan warning to a reply

How to carry another warning of a project's plan across the API, or the clash warning into another reply, and what must
stay (`README.md`).

## Steps
1. **Core first.** The plan carries the warning as a type that says "found", "none" and "not read" apart
   (`PlanClashes`); the server never computes one. A fixed word gets a `name()` read from a word list in the core's
   `words/`, and the list is exported (`pin_words()`, `clash_state_words()`), so the server writes the word through
   `name()` and the words test reads the list.
2. **Contract.** One required field on each reply, `oneOf` over a `state` word: `read` with the list, `unread`
   alone. Names and paths are `Label`s; a fixed word is an `enum` schema of its own, but a word that picks a
   `oneOf` variant (`ClashPin`'s `kind`) is a `const` on each variant and a key of the discriminator's mapping,
   which the words test reads. Add an example with the
   warning and one unread per operation, say "since" in the descriptions, and move the minor version unless the
   release's bump is still unreleased (`../api-contract.md`).
3. **Server.** One module beside `api/clashes.rs`, in `api/` because every reply shares it: a struct whose state word is
   the core's `name()` and whose `#[serde(flatten)]` part holds what the state carries (`of(&core type)`), one small
   struct per schema, each with its own `of`. The `Unread` arm drops the error. Unit tests in `<module>/tests.rs`.
4. **Replies.** Add the field and the one call (`Clashes::of(self.plan.clashes())`) to each reply's struct.
5. **Client and stub.** A types file in `web/src/lib/api/` (the union, so "unread" has no list to read; its tags are the
   words test's web side; `pinWords` switches on `kind` without a default, so a new kind fails the type check, but
   `ClashWarning.svelte` reads the `state` with `{#if "unread"}` and an else branch, so a new state that carries
   `groups` would be shown as `read`: add its branch by hand), the field on the reply types, a cases file in `web/stub/`
   reading the contract's examples, and a switch on `StubProjects` for the unread state.
6. **Tests.** `testing.md`.
7. **Docs.** `docs/api/README.md` (its paragraph; the Denylist table for a warning naming a path), this folder.

## Worked example: `getDraftPreview`
`getIncoming` was the first reply; the draft's preview followed the steps. `DraftPreview::clashes` was there (1);
`DraftPreview` got `clashes` with the same `$ref`, the `twoVersions` example (a remedy, and a commit against a
version) and `clashesUnread` (2); nothing new in the server module (3); `draft.rs` got the field and
`Clashes::of(&preview.clashes)` (4); `DraftPreview` in `draft-types.ts` got `clashes: PlanClashes`, and `StubClashes`
its `draft` half (5). A third reply (a status with version facts) repeats 2, 4 and 5.

## What must not change
- "Not read" is never "none": no boolean beside a list, no empty list for `unread`.
- `unread` carries nothing: no reason, no message, no path.
- The warning never changes the status, the plan or its identifier, and never refuses a reply.
- The server maps: it filters, sorts and words nothing, and no warning is found outside the core.
- A name or path from a library file is a `Label`; no content travels in a warning.
