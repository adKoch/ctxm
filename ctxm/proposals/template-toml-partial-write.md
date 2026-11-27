# template-toml-partial-write
Proposed by: problem-solver, task `REQ-010-3G-git-release` (fix round 1, 2026-11-27).

Proposed: make a `template.toml` write that fails part-way (a full disk) recoverable, because `fs::write` can leave a partly written file that the undo neither recognises as its own, restores nor reports; this was so before 3G.
