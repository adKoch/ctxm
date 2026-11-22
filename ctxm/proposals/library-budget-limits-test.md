# A saved test for budget.sh's Limits in the library
Proposed by: problem-solver, task AD-REQ-009-A3-library-check fix round 1 (2026-11-22)

Proposed: a check that `budget.sh`'s Limits header matches the probes in a saved test (QUIT status, KILL backstop, terminal write under tostop), why: these were proved only by probes this round; a `script`-based test would hold them, but it needs util-linux's `script` listed as a library tool, which is the owner's decision.
