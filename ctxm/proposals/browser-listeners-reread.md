# Read the browser's listeners again before its stop
Proposed by: foundation-worker, task REQ-012-2J-browser-pipe (2026-11-22)

Proposed: read the browser's listeners again before its stop; today they are read once, when it first answers, so a listener opened later in a run is not seen.
