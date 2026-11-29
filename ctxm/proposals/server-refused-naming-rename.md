# Rename server refused_naming
Proposed by: inspector, task `REQ-010-7H-e2e-runners` r1.

Rename the local `refused_naming(sandbox, named: &[&str])` in `crates/server/tests/contract/incoming_pins.rs:14`; it now shares a name with `expected_runs::refused_naming` but means something else (an API reply, a list of names), the same hazard 7H removed for `ok`.
