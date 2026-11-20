# Audit step and a time budget for the check
Proposed by: librarian, task `seed` (2026-11-20).

> Proposed: add a `scripts/audit.sh` step (cargo and npm audit, offline where possible) and a `.cache` time-budget wrapper for `check.sh`. Both close the nix and network-security gaps above.

Gaps it answers: no audit command, so nothing blocks a merge on a known-vulnerable dependency (network-security rule
12); `check.sh` has no budget stop and the 5-minute default is not checked (nix, coding).
