# A root-visible skip for the read-only config tests
Proposed by: problem-solver, task `REQ-010-7E-cli-test-nits` fix round 1.

A dynamic skip for the read-only tests that a root run can see (for example a guard in `scripts/test.sh` that says when it runs as root), because today the harness reports both as passed with nothing checked.
