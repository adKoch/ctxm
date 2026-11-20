# Proposal: start_run waits until the run's group exists
From: problem-solver, task REQ-012-1G-checks-followup round 1 (2026-11-20).

Proposed: a stop issued just as a run starts can miss it. `start_run` returns before `timeout 0` has made the run's process group, so in that moment `stop_run` finds no group and returns at once (seen when the F2 probe answered at 0 s). If the holder then lives on, the run goes unstopped; the watch only covers a holder that dies. Fix: have `start_run` wait until the group exists.
