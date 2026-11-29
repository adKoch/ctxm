# lost-commit-arm-core-test

Proposed by: problem-solver, task REQ-010-4Kb-server-followups (fix r1).

Proposed: a core test, with a store whose listing does not read the tag's object, for `open_release`'s `lost_commit` arm (core, 4N or later). Why: the git store never reaches it, so its words are only checked in core unit tests, if there.
