# 7K r1 proposals
Proposed by: inspector, task `REQ-010-7K-probe-tools` r1.

- Name `scripts/probe-0.7-project.sh` in the header of `tests/e2e/src/legacy_sandbox.rs:12-14` (it still says "which the flake does not build").
- Move `quoted` and `store_path_pattern` out of `scripts/lib/default-shell-closures.sh` into a helper file of their own (joins `script-error-quoting-one-function`, `7k-follow-ups`).
- Decide whether `draft_sandbox::own_part_locked_by_0_7()`, the other fixture carrying a 0.7 lock as text, gets the same comparison.
