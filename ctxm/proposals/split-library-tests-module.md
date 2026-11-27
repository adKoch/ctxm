# split-library-tests-module
Proposed by: problem-solver, task `REQ-010-3E-release-plan` (fix round 1, 2026-11-27).

Proposed: split `crates/core/src/library/tests.rs` by moving its flattening scenarios into their own module, because
the file is already over the 200-line limit (clean-code 13; 206 on main, 211 after 3E) and every new test module adds a
line to it.

Also (inspector, 3H r3): `library/tests.rs` is 213 lines.
