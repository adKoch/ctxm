# Proposal: the default-shell check sees evaluation-time reads
From: inspector, task REQ-012-1B-flake-audit-chromium round 2 (2026-11-20).

Proposed: seed an evaluation-time read of an advisory input into the default shell (for example a `_DAY` variable) and see whether `scripts/check-default-shell.sh` catches it; if not, extend the check or narrow its header and the page. Why: the rule is about fetching, and the check reads only the closure (N1).
