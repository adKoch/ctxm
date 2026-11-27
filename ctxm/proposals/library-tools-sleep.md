# library-tools-sleep
Proposed by: inspector, task `AD-REQ-009-B3-compare-setups` (AD-B4 inspection r1, 2026-11-27). Library.

Proposed: add `sleep` to the library scripts' tool checks and tool lists (`check.sh`, `compare-setups.sh`, README
Tools), because `scripts/lib/budget.sh` calls it in every budgeted script. It is a library-wide gap outside B3's scope.
