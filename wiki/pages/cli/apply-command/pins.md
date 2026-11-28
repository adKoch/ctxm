---
covers: [crates/cli/src/commands/named.rs, crates/cli/src/commands/apply/planner.rs, crates/cli/src/commands/apply/applied.rs, crates/cli/src/commands/apply/added.rs, crates/core/src/draft/pinned.rs, tests/e2e/tests/cli_pin_commit_refusals.rs, tests/e2e/tests/cli_show_versions.rs]
reviewed: 2026-11-28
---
# Pins in `apply`, `draft add` and their reviews

How the CLI reads a template's pin from the command line, refuses one it cannot read, and writes pins for people
(REQ-010 A1.3, A1.4, D7, D8). User-facing description: `docs/cli.md`.

## Reading and refusing
- `commands/named.rs` is the one reader of `<template>[@<version>] [--commit <id>]`, shared by `apply`, `draft add`
  and `update` (`Named::read`; a version with a commit is refused before the library is opened).
- `apply` chooses the pin only once, inside the core's `plan_applying_to`. The review, the written line, the
  `applied` record and the registry take it from the plan's history (`AppliedPlan::applied`), so a release landing
  between two steps cannot make them disagree with the lock.
- `--commit` names a commit the library has, but the template may not be in it (a name the library lacks, a case
  variant, a template added later). `apply` refuses that when it plans, and `draft add` when `pin_for_draft` (`core/draft/pinned.rs`) reads
  the template at the pin. Both refusals go through `Named::refused`: the `@` hint for a name read as one name, then
  `; nothing was written`. The `update` refusal of a template not applied uses the same `named::at_sign_hint`.

## Writing pins for people
- One function, `named::pin_named`, writes a pin: `coding@2.0`, or `nix (commit <c>)` for a commit pin. It is used
  in the added and draft reviews (`each at its pin (coding@2.0, nix (commit <c>))`), in the update's move lines and
  on the draft printout's `  pins:` line.
- A heading or written line that already prints the commit names the one template beside it
  (`review::named_at_pin`: `coding@2.1-b`, or the bare name for a commit pin).
- A whole (the draft) is named by `added::read_at`: `commit <c>` when every template is a commit pin at the planned
  commit, else every pin. So `apply the draft (coding@2.0, nix (commit <c>), source local)` and `Applied the draft
  at coding@2.0, nix (commit <c>): ...` never hide a version behind the library's commit.

## Tests
- E2e: `cli_pin_commit_refusals.rs` (`apply` and `draft add` with a real commit the template is not in, nothing
  written in the home or the library), `cli_apply_pins.rs`, `cli_apply_pin_refusals.rs`, `cli_draft_pins.rs` (the
  printout, the porcelain order, the draft's heading and written line, a pin taken out with its template),
  `cli_draft_pin_refusals.rs`, and `cli_show_versions.rs` (`show <template>@<version>`, which writes nothing).
- Unit: `apply/added/tests.rs` (`pins_told`, `read_at`).
- `commands.rs` denies `clippy::indexing_slicing` in `apply`, `draft`, `named` and `update` outside tests: an
  empty-list invariant there is `expect("<why>")` (rust rule 5).
