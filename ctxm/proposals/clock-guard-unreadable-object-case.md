# Saved case for the clock guard's unreadable-object refusal
Proposed by: problem-solver, task `REQ-010-7J-e2e-layout-paths` fix round 1.

The guard's refusal for an unreadable object has no saved case. It could go into the saved test `clock-guard-saved-test` already proposes, with the damaged-object probe (`probe_a_damaged_object_before_a_head_helper` in `ctxm/tmp/REQ-010-7J-e2e-layout-paths/probe_clock_guard.rs`).
