---
covers: [crates/core/src/history/own/defaults.rs, crates/core/src/history/lock/versions.rs, crates/core/src/unapply/own.rs, crates/core/src/unapply/error.rs, crates/core/src/unapply/template.rs, crates/core/src/unapply/tests/own_layer/leaving_default.rs]
reviewed: 2026-11-28
---
# The template defaults kept for the own layer

The lock keeps the templates' variable defaults an own layer's rendered parts read, so such a part stays as it
was rendered when every template leaves (REQ-011 §3; 0.7 refused that unapply). The layer: `own-layer.md`.

- **Rule (REQ-011 §3):** unapplying every template keeps an own part that renders a variable only a template's
  default fills, as it was rendered, instead of refusing the whole unapply.
- **Rule (REQ-011, notes on feel and risk):** the unapply writes nothing the plan did not show.

## What is kept, and where
- `History::defaults`, the lock's `[defaults]` table (format 7, between `[values]` and `[[templates]]`, written
  only when there are some): every variable the whole's templates declare, flattened, with its default.
- `own_layer_defaults(own, template_variables)` (`history/own/defaults.rs`) decides: all of them when a part of the
  layer has `render`, none otherwise. So a project without a rendered own part records nothing, its lock differs
  from 0.7's only in the version, and its updates stay up to date.
- Written by `update/whole.rs` (`plan_files`, from `flatten_with_own`'s variables): every plan of a project with an
  own layer goes through it (update, a template added or taken out, a draft applied), so an update that brings a
  new default refreshes the table. `apply/plan/records.rs` (a project's first template) keeps none: no own layer
  exists yet. Resolving and a held file's unapply carry the table on.
- Read only by `unapply/own.rs` (`OwnParts::read`): `RenderContext::new(&history.defaults, &history.values,
  builtins)`, so a project value wins over a default as in every render (ADR-007).

## A lock from before format 7
It keeps no defaults (a non-empty `[defaults]` in a lock of version 6 or older is `NeedsVersion`: "`defaults` needs format
version 7"). A part reading a default is then refused as 0.7 refused it, with nothing planned:
`UnapplyError::OwnPartUnrendered` prints the render error naming `.ctxm/own/<target>` and the variables nothing fills,
and the way out: `ctxm update` first, then unapply again; a template the library no longer holds is to be brought
back, or ctxm pointed at the library that holds it. That
update is not up to date once (`is_up_to_date` compares histories, for `update`, `update --all` and the API's incoming alike; the core test plans every template, as the last two do: `unapply/tests/own_layer/defaults.rs`): its files are `unchanged` and it writes the
lock with the table.

## Checks
- A cloned lock is input from outside: a default's name follows the variables' rule (`History::validate`,
  `HistoryError::InvalidDefault`), on save and on read; its value reaches a fragment as text, never as a template.
- The identifier of an unapply plan hashes the lock before, re-rendered (`unapply-plan/README.md`), and the own
  part on the original (`plain`), so it changes whenever the kept text would.
- One template of several taken out (`unapply --template`) re-plans the others with the library; an own part
  reading a default only the leaving template declares fails there as `UnapplyError::DefaultLeaves`: the render error,
  then that nothing fills the variable once the template is out and to set a value on a draft first (`ctxm draft
  set-var <name>=<value>`, `ctxm apply`), with the default each had, read at the pin recorded for it. A held file
  keeps `[defaults]` only with an own-layer file.

## Tests
`unapply/tests/own_layer/defaults.rs` (kept as rendered, after an update, a 0.7 lock refused), `leaving_default.rs`
(the advice's default at the leaving pin),
`history/tests/lock_defaults.rs` (the table reads back, refused before format 7 and under a hostile name; kept only
with a rendered part), `tests/e2e/tests/cli_unapply_own_defaults.rs` (the acceptance, a stale identifier, a project
locked by 0.7 before and after an update; fixture `draft_sandbox::applied_own_part_reading_a_default`).
