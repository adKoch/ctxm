# releases-read-checked-name
Proposed by: foundation-worker, task `REQ-010-3E-release-plan` (submission, 2026-11-27).

Proposed: 3B r2 nits 13 and 14 as a small item with `tests/e2e/src/released_templates.rs` and `tests/e2e/tests/git_adapter_{commits,releases}.rs` in scope (call lines only), using the new `TemplateName`, because they cannot be done in 3E's scope.

Also (standard-worker, `REQ-010-3F-library-status-core`, 2026-11-27): now that `Releases::of_template(store, &TemplateName)` exists, put `Releases::read` on `TemplateName` only.

Also (inspector, 3F r1): move `plan_release` (`release_plan.rs:46`) from `Releases::read(…, &template.at(version))` to `Releases::of_template`, and retire the reference form where only a name is meant.
