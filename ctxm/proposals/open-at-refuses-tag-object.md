# open_at refuses an annotated tag object's id
Proposed by: foundation-worker, task REQ-010-3C-git-tags (2026-11-22)

Proposed: `open_at` refuses the id of an annotated tag object, as `open_commit` does — today it pins the tagged commit, so the port's "takes a commit id as `open_at` does" is not quite true; this changes behaviour of an existing read, so it is not mine to do.
