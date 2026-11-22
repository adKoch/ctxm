# open_at refuses an annotated tag object's id
Proposed by: foundation-worker, task REQ-010-3C-git-tags (2026-11-22)

Proposed: `open_at` refuses the id of an annotated tag object, as `open_commit` does — today it pins the tagged commit, so the port's "takes a commit id as `open_at` does" is not quite true; this changes behaviour of an existing read, so it is not mine to do.

Also proposed by the problem-solver, task REQ-010-3C-git-tags fix round 1 (2026-11-22): make `open_at`'s ambiguity count only commits, as `open_commit`'s now does, because the two entry points to a commit id now disagree about a commit plus a blob sharing an abbreviation. It is a behaviour change to pins, so it is outside 3C.
