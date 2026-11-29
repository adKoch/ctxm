---
covers: [crates/server/src/api/clashes.rs, crates/server/src/api/clashes/**, crates/server/src/api/incoming.rs, crates/server/src/api/draft.rs, web/src/lib/api/clash-types.ts, web/stub/clash-cases.ts]
reviewed: 2026-11-28
---
# Plan warnings in the API

What `getIncoming` and `getDraftPreview` say about the two versions of a template their plan reads (`clashes`, contract
0.7.0; behaviour `use-two-versions`), and where to start reading. Adding a warning: `extending.md`.

## Rules
- **Rule (REQ-010 d):** a plan reply carries the clash warning of its plan: the entry, both pins and any newer
  release that removes the clash, as `ctxm status` names them.
- **Rule (main, on the owner's delegation of 0.8's decisions; `ctxm/plans/v0.8.md`, item 4R and "Main's answers
  (2026-11-28)", answer 3):** clashes the plan could not read are a fixed word without the error's text, never a
  refusal: the plan, its `planId` and the status are as they would be.
- **Rule (main, on the owner's delegation of 0.8's decisions; `ctxm/main/decisions-0.8.md`, "4P r1"):** "not read"
  is never shown as "no clash".
- The server maps the plan and decides nothing (`.claude/rules/multi-component.md`, rule 5): it finds, orders and
  words no clash.

## What a reply holds
`clashes` is the contract's `PlanClashes`, one field in the shape of the core's enum
(`../../core/history/plans/update/clashes.md`):
- `{ state: "read", groups }`: one `ClashGroup` per template and pair of pins, none when nothing clashes. A group
  has `template`, `replaced` and `used` (`ClashPin`, a `oneOf` over `kind`: `version` with `version`, `commit` with
  `commit`, `now` with neither; no field is null),
  `removedBy` (`ClashRemedy`: `release` and `links`, each `<template>@<version>`, or null) and `entries` (`fragment`,
  `target`). It carries what the porcelain `clash` record prints, in the contract's shapes.
- `{ state: "unread" }`: the word alone. A client must name the state before it can read `groups`, so the web type
  cannot show an unread warning as an empty one.

`getIncoming` gives `UpdatePlan::clashes()`, the pins after the update, whatever `file=` names; `getDraftPreview`
gives `DraftPreview::clashes`. An update moves every template to its latest release, so a remedy shows in a draft
that holds a template at an older version.

Text: names and paths are `Label`s (a library file chooses them); a version and a full commit id are plain ASCII.
The core refuses a control or invisible character in a path before any plan (`422 plan-refused`, the path escaped).
An entry is two paths, never content: a clash on a denylisted target (`.env`) names the path alone.

Words: the `ClashPin` kinds (`version`, `commit`, `now`) are `ctxm_core::pin_words()` and the state (`read`, `unread`)
is `ctxm_core::clash_state_words()`; the server writes each through `LayerPin::name` and `PlanClashes::name`, never a
word of its own, and `words.rs` of the contract tests compares the core, the contract and the web type. A plan never
sends `now` (`clashes_of_plan` names the held library as its commit); it is listed because the core's pin has it.

## Reading order
1. `docs/api/openapi.yaml`: `PlanClashes` down to `ClashEntry`, then the `twoVersions` and `clashesUnread` examples
   of both operations.
2. `crates/server/src/api/clashes.rs` (shared by both replies): `Clashes::of`, then `Group`, `Pin`, `ClashRemedy`,
   `Entry`.
3. `api/incoming.rs` and `api/draft.rs`: the field and the one call each.
4. The tests, in `testing.md`; each opens with the break it catches.
5. `web/src/lib/api/clash-types.ts`, then `web/stub/clash-cases.ts` and `StubProjects.loseClashes`.

| Item | What it covers |
|---|---|
| `extending.md` | Adding a plan warning to a reply, or the clash warning to another reply; what must not change |
| `testing.md` | The tests of a plan warning: fixtures, the abuse cases, the words test |
