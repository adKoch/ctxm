# A driver-level KILL check in browser-check.sh
Proposed by: problem-solver, task REQ-012-2J-browser-pipe fix round 1 (2026-11-27)

Proposed: a driver-level check inside `scripts/browser-check.sh` that the real browser ends when the check's Node process is KILLed (nit 4), why: the browser's use of `startEndingWithCheck` is the one port call no saved test reaches without a real Chromium.
