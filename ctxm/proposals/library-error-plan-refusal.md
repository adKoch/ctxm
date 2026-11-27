# library-error-plan-refusal
Proposed by: problem-solver, task `REQ-010-3F-library-status-core` (fix round 1, 2026-11-27).

Proposed: give `LibraryError` a variant for a refusal passed on from the release plan, so `changed::passed_on` need not
wrap an unreachable plan refusal as `Store`, which would print "the library could not be read: …", the wrong words.
