# release-head-switch-refusal
Proposed by: problem-solver, task `REQ-010-3G-git-release` (fix round 1, 2026-11-27).

Proposed: decide whether a `HEAD` switched to another branch with the same tip between the plan and the write needs a refusal before the first object, because the release lands on the branch that was checked out, but the released text is left staged on a branch that does not hold it.
