# real-refresh-in-release-test
Proposed by: foundation-worker, task `REQ-012-2G-audit-followups` (submission, 2026-11-27).

Proposed: the next milestone or final test runs one real `scripts/update-advisories.sh` in a scratch clone, because it
is the only end-to-end check of the controls-before-install step with real downloads (not run here, for the download).

Related Docs line from the same submission: missing a T-2/T-3 caselist line for a real refresh with the controls step
(only the probes cover the real tools).
