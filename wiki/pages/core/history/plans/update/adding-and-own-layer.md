---
covers: [crates/core/src/update/whole/**, crates/core/src/update/mod.rs, crates/core/src/apply/**]
reviewed: 2026-11-28
---
# Updating together: adding a template and the own layer

How a whole (`whole.md`) takes in a template added later, and how it keeps the project's own layer and a draft's values.

## Adding a template
`apply::plan_applying_to` (TSK-154, REQ-009 §2.1, REQ-010 A1.3) on a project with templates refuses one it lists
(`AlreadyApplied`) and a version pin whose release moved, else returns `Applying::Added`: `update::plan_added_at`
appends the template, at the pin `choose_pin` gave it, to the history's list and plans that whole with
`plan_update`'s steps (`plan_whole`), the templates there were at the pins they have. So the result is an
`UpdatePlan`: it can leave conflicts and drop files of templates that changed. Its identifier uses the update's tag
with the added template as the request's. A missing template is `NotApplied` only in `plan_update`; adding passes on
the other errors as `ApplyError`. `plan_applying` and `plan_added`, which move every template to the request's
commit, are crate-private and left for the core tests that still plan through them.

## The own layer and a draft's whole
- Every whole has the project's own layer on top: `render` flattens with `flatten_with_own` and reads an own
  entry's bytes from the layer. Update, adding and taking out read it from `.ctxm/own.toml` (`read_own_layer`), so
  it stays on top; a file it writes lists `.` last (`Before::templates_of`). An own entry of an update, adding or taking-out plan is named `.ctxm/own/<target>`, where its content was read (`Recording::own_folder`; a draft's is `.ctxm/draft/own/<target>`); the name is hashed into the identifier.
- `Whole.recording` (`update/whole/recording.rs`) says what the plan records: `Update` (the pins chosen; also a template added at its pin), `Added` (`plan_added` only), `TakenOut` (give back,
  unapply's tag) or `Drafted` (TSK-167: the draft's values only, give back, own layer stored and draft removed in the
  write plan, tag `ctxm apply draft 1`).
- `update::plan_drafted` returns a `MarkedPlan` (the plan and each file's line marks by path); its request's
  `template` is empty, as only an identifier reads it. A plan that looks up no applied template or pin
  (adding one, taking one out, a draft) fails only as an apply does: it returns `ApplyError`. Details:
  `../../ctxm-folder/draft-apply.md`.

