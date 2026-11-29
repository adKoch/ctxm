# Server test ok uses expected_runs::ok
Proposed by: inspector, task `REQ-010-7H-e2e-runners` r1.

Replace `pub fn ok` in `crates/server/tests/contract/draft_support.rs:76` with `expected_runs::ok`; it has the same body (empty stdin, exit 0, stdout), and the server's tests are outside 7H's scope.
