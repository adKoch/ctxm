---
covers: [crates/core/src/unapply/**, crates/core/src/update/whole/**]
reviewed: 2026-11-28
---
# Unapplying one template of several, or every template

Two requests of the unapply plan beyond one template (REQ-009 §2.2, ADR-022 §2); the base plan is `README.md`.

## One template of several (TSK-155)
`plan_unapplying(library, project, &TakeOut { template, project })` (`unapply/template.rs`; REQ-009 §2.2, ADR-022
§2) takes one template out. Refusals first, as `Template`: no lock or an unlisted template is `NotApplied`, a
`conflicted` file of it `Conflicted`.
- **The last template:** `Unapplying::Last`, the plan of `plan_unapply(Template)` above, identifier included; the
  library is never read.
- **Others left:** `Unapplying::Others(UpdatePlan)`: `update::plan_taken_out` plans the templates left as one whole,
  like an update (`../update/whole.md`), the library opened at `pin_after(history, template)` (the first other
  template's source and commit), which the caller opens. Each template left is read at its own pin, as an update
  reads it (`listed_at`, `../update/pins.md`): a version at its release, another commit at that commit, so none is
  read as the library is now. The templates left keep their pins (`Recording::pins_after`), and each one pinned
  to a version is checked first: a release that names another commit now, or none, is `UnapplyError::Pin`
  (`check_version_pins`, `../../version-pins/README.md`). No values change. Per file: `restore.md`, "One template of
  several". Planning errors are `UnapplyError::Plan`; a variable only the leaving template's default filled is
  `DefaultLeaves`, that default read at its own pin (`../../ctxm-folder/own-layer-defaults.md`). The plan's
  `clashes()` warns of the versions of one template the templates left read together (`../update/clashes.md`).
- **The template always leaves (REQ-009 §6.2, TSK-169):** a file only it wrote is given back with
  `given_back::release`, which releases a file the restore would hold (`Release::Keep`: as the owner left it, no
  longer managed), so no file names the template, it leaves the lock and a later update never plans its parts.
  A draft that drops a template releases its files the same way (its `GiveBack` is `release` too, TSK-171;
  `../../ctxm-folder/draft-apply.md`).
- History after: as an update's, then `unapply::finish_taken_out` (shared with a draft applied): the recorded
  folders no managed file is left in go once empty.
- Identifier: the update's (`ctxm update plan 2`, request = the template taken out with the pin, no values) hashed
  again under `ctxm unapply plan 3` (`taken_out_id`), so it never equals an update's or a 0.6 unapply's.
- Without an own layer `plan_unapply(Template)` plans as in 0.6 (with one: below). The CLI (TSK-156) calls
  `plan_unapplying` only when another template is left, else `plan_unapply`
  (`../../../../cli/unapply-command/taking-out.md`).

## Every template at once (TSK-168)
`UnapplyRequest::Everything` (REQ-009 §2.2): the plan above over every file, no library; per file
`restore.md`. Every template counts as touched (`remaining.rs`), so each goes once no held file names it.
Identifier: kind `everything`, empty name. On one template the plan is `Template(name)`'s but for that, so the CLI
sends `Template` there (0.6's identifier).

## No template left, an own layer (TSK-169)
`Everything`, `Template` of the only one, or `File`/`TakeOriginal` of the last file a template writes (a held file
finished later; `leaves_no_template`) selects every file, the own layer's included, and the own parts stay as plain
text while the layer leaves `.ctxm/` (`unapply/own.rs`, `../../ctxm-folder/own-layer-unapply.md`). `TakeOriginal` still
gives its file exactly the original, own part not kept. Hence `plan_unapply(project, request, &ProjectBuiltins)`:
an own part is rendered without the library.

Tests: `crates/core/src/unapply/tests/` (a `MemoryProject` applied with `plan_first_in_any_commit`
(`library/tests/apply_at_commit.rs`), then edited);
`tests/taking_out.rs` one template of two, `taking_out/leaves.rs` its held files released, `tests/everything.rs`
both (with `taking_out/setup.rs`), `tests/own_layer.rs` an own layer (applied from a draft).
