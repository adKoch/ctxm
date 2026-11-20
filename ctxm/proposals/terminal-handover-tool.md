# Proposal: a tool that hands the terminal to a budgeted run
From: problem-solver, task REQ-012-1A-script-budgets round 2 (2026-11-20). For the owner (a new tool).

Proposed: decide whether a run that holds the terminal fully (stopped by nothing even under `stty tostop` with Node) is worth a tool that can call `tcsetpgrp`. This is the one remaining case of finding 1.
