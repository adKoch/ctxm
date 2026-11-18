# TSK-154 status
- Core: `plan_applying` -> `Applying::{First(ApplyPlan), Added(UpdatePlan)}`; `plan_added` in update/mod.rs.
- First-apply id with old tag "ctxm apply plan 1" equals main's: 2b716d49... (go_library, project_with_claude_md). Tag now 2.
- Committed 17bdb989 (core + CLI + wiki). Returned Exception (input-required) for e2e scope.
- Scope extended (option 1): refusals test lines 89-91 removed, cli_apply_adds.rs added; check.sh passes. Submitted.
- Review round 2: reason comments on the repeated conflict lines, Session::run split, routing test simplified.
- Out of scope blocker: tests/e2e/tests/cli_apply_refusals.rs asserts the removed refusal; CLI e2e test needs tests/e2e.
