# Proposal: coreutils listed in the dev shell
From: foundation-worker, task REQ-012-1A-script-budgets (2026-11-20).

Proposed: list `pkgs.coreutils` explicitly in the dev shell's packages (`flake.nix`, 1B's file) — `budget.sh` uses `timeout`, `env` and `sleep`, which today come only implicitly through `mkShell`'s stdenv (checked: `/nix/store/…coreutils-9.11/bin/timeout`).
Also proposed by: reviewer, task REQ-012-1A-script-budgets round 1 (2026-11-20).

Also (problem-solver, 1A round 2): `budget.sh` now also uses `tail` from coreutils.
