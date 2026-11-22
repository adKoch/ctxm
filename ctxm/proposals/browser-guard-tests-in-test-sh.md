# Proposal: the browser guards' tests in scripts/test.sh
From: foundation-worker, task REQ-012-1D-browser-drivers (2026-11-21).

Proposed: run `scripts/browser/tests/*.test.mjs` in `scripts/test.sh`. Why: the guards' abuse cases would then run in the minimal check, not only when the browser check runs. (1C round 2 adds `node --test` to `scripts/test.sh` for the audit; this would join it.)
