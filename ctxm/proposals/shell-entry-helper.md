# Proposal: a shared helper that enters a named shell
From: inspector, task REQ-012-1B-flake-audit-chromium round 1 (2026-11-20).

Proposed: a shared helper in `scripts/lib/` that enters a named shell unless its variable is set, done before or with 1C and 1D. Why: both need it, neither has `scripts/lib/**` in scope, and without it each writes its own entry code beside `ensure_devshell` (finding 6).
