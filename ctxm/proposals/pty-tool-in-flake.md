# Proposal: a pty tool in the flake for terminal probes
From: inspector, task REQ-012-1A-script-budgets round 1 (2026-11-20). For the owner (a new tool).

Proposed: a pty tool in the flake for terminal probes — the worker's `p5` and `p10` use the host's `script` (util-linux), which nix rule 1 does not allow in a record, and T-1 will need the same for Ctrl-C on a terminal. A new tool is the owner's decision.

Also proposed by: problem-solver, task REQ-012-1A-script-budgets round 2 (2026-11-20) — to replace the host's `script` in the terminal probes (t1, j1, p5, p10).
