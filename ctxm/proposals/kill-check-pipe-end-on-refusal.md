# kill-check-pipe-end-on-refusal
Proposed by: problem-solver, task `REQ-012-5S-script-followups` (fix round 1).

"Proposed: let `stopHeldBrowser` or `heldBrowser` in `scripts/browser/lib/kill-check.mjs` destroy the received pipe end when the holder's folder is refused. Why: on the refusal path the handle is left open until the process exits; it is harmless now because a refusal ends the run, but it is a leak."
