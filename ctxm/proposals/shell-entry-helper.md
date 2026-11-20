# Proposal: a shared helper that enters a named shell
From: inspector, task REQ-012-1B-flake-audit-chromium round 1 (2026-11-20).

Proposed: a shared helper in `scripts/lib/` that enters a named shell unless its variable is set, done before or with 1C and 1D. Why: both need it, neither has `scripts/lib/**` in scope, and without it each writes its own entry code beside `ensure_devshell` (finding 6).

Widened by: inspector, task REQ-012-1B-flake-audit-chromium round 2 (2026-11-20): Proposed: widen proposal `toolchain-names-entry-scripts` to the host `google-chrome` line in `toolchain/shells.md` and the hand refresh command in `toolchain/README.md`, and add to proposal `shell-entry-helper` that a script enters its shell before it takes its budget. Why: 1C and 1D do not have the toolchain pages in scope (N7, N8).
