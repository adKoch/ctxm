# library-commit-pin-http-status

Proposed by: problem-solver, task REQ-010-4Kd-pin-refusals-name-template (fix r1).

Proposed: decide whether `LibraryError::CommitPin` should answer something other than 500 `library-unreadable` where it is not inside a plan (it is 422 `plan-refused` inside one). It is a refused pin, not an unreadable library, but changing the status is a contract change, so I kept the old one.
