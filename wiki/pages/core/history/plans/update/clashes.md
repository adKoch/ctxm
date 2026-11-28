---
covers: [crates/core/src/library/clash/plan.rs, crates/core/src/library/clash/groups.rs, crates/core/src/update/whole.rs, crates/core/src/update/plan.rs, crates/core/src/apply/plan.rs]
reviewed: 2026-11-28
---
# The clash warning in a plan

Every plan the core makes says which versions of one template its templates read together, as `ctxm status` does (REQ-010 d; behaviour `use-two-versions`).

- **Rule (REQ-010 d):** a plan carries the clashes of the templates it plans, grouped per pair of pins (`ClashGroup`, `../../../library/versions/two-versions/clash.md`), in `plan.clashes()`.
- **Rule (main, 2026-11-28, answer 4):** a layer the plan reads as the library it holds (`ReadFrom::Now`, a commit pin at the opened commit) is keyed as that commit, so a version released there is the same layer and no false clash shows, and the warning names a commit, never `now`.
- **Rule (main, 2026-11-28, answer 3):** the warning informs and never decides the write: if finding the clashes fails (a store that cannot list or open a release in the remedy trial) the plan, its identifier and its write plan are as they were, and `PlanClashes::Unread` holds the error to say so.

## Which plans
`UpdatePlan::clashes()` for the update (every template, one, a named version or commit), an added template, the templates left by `unapply --template`, and the draft's plan and `DraftPreview::clashes`; `ApplyPlan::clashes()` for the project's first template. All come from `clashes_of_plan(library, &listed, opened)` (`library/clash/plan.rs`) over the `listed_at` list the plan flattened, so it never names a layer the plan does not read. The identifier does not change: its inputs already cover the pins.

Tests: `update/tests/plan_clashes*.rs`, `apply/tests/plan_clashes.rs`, `draft/tests/preview_clashes.rs`, `unapply/tests/plan_clashes.rs`.
