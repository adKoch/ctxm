# The 0.7.0 fixture program as an e2e example
Proposed by: foundation-worker, task `REQ-010-7K-probe-tools`.

Move the fixture-on-disk program to `tests/e2e/examples/` (run with `cargo run --package ctxm-e2e --example ...`), because the check would then compile and lint it and a renamed e2e name would fail `scripts/check.sh` instead of the next probe run; it needs the e2e area and a decision on where its build output goes (`target/` is outside `.cache/`).
