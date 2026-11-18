---
covers: [crates/core/src/unapply/**, crates/core/src/update/whole/**]
reviewed: 2026-11-18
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
  like an update (`../update-whole.md`), at `pin_after(history, template)` (the first other template's source and
  commit; every template shares one pin since TSK-153/154). The caller opens the library at that pin. No values
  change. Per file: `../unapply-restore.md`, "One template of several". Planning errors are `UnapplyError::Plan`.
- History after: as an update's, then `unapply::finish_taken_out`: a template a held file still names stays listed
  (in its old place and pin), and the recorded folders no managed file is left in go once empty.
- Identifier: the update's (`ctxm update plan 2`, request = the template taken out with the pin, no values) hashed
  again under `ctxm unapply plan 3` (`taken_out_id`), so it never equals an update's or a 0.6 unapply's.
- `plan_unapply(Template)` itself is unchanged. The CLI (TSK-156) calls `plan_unapplying` only when another
  template is left, else `plan_unapply` (`../../../../cli/unapply-command/taking-out.md`).

## Every template at once (TSK-168)
`UnapplyRequest::Everything` (REQ-009 §2.2): the plan above over every file, no library; per file
`../unapply-restore.md`. Every template counts as touched (`remaining.rs`), so each goes once no held file names it.
Identifier: kind `everything`, empty name. On one template the plan is `Template(name)`'s but for that, so the CLI
sends `Template` there (0.6's identifier).

Tests: `crates/core/src/unapply/tests/` (a `MemoryProject` applied with `plan_apply`, then edited);
`tests/taking_out.rs` one template of two, `tests/everything.rs` both (with `taking_out/setup.rs`).
