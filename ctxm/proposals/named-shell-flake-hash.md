# Proposal: tie CTXM_SHELL to the flake's hash
From: problem-solver, task REQ-012-1G-checks-followup round 1 (2026-11-20).

Proposed: tie `CTXM_SHELL` to a hash of `flake.lock` and `flake.nix`, so a named shell entered before the flake changed is entered again instead of reused.
