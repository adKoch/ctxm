# closed-stderr-asking-run
Proposed by: inspector, task `v0.8-closed-stdout` (inspection r1, 2026-11-27).

Proposed: decide whether a closed stderr with an asking run should also refuse. The review is shown on stdout, but the `Apply? [y/N/d=show diff]` question and the abort note go to a descriptor nobody reads, while stdin still accepts `y`.
