# Proposal: a budget for scripts/install.sh
From: foundation-worker, task REQ-012-1A-script-budgets (2026-11-20).

Proposed: a budget for `scripts/install.sh` — it is the only script without one; needs a decision between host `timeout`, entering the dev shell, or keeping the documented exception (a cold first `nix build` may also exceed 300 s).
Also proposed by: reviewer, task REQ-012-1A-script-budgets round 1 (2026-11-20).
