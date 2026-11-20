# Proposal: the toolchain page names the shell-entry scripts
From: problem-solver, task REQ-012-1B-flake-audit-chromium round 2 (2026-11-20).

Proposed: once 1C and 1D add their shell-entry scripts, `toolchain/README.md` "Updating" should name them, not "the scripts entering the others". Why: the page can only point to them once they exist.

Widened by: inspector, task REQ-012-1B-flake-audit-chromium round 2 (2026-11-20): Proposed: widen proposal `toolchain-names-entry-scripts` to the host `google-chrome` line in `toolchain/shells.md` and the hand refresh command in `toolchain/README.md`, and add to proposal `shell-entry-helper` that a script enters its shell before it takes its budget. Why: 1C and 1D do not have the toolchain pages in scope (N7, N8).
