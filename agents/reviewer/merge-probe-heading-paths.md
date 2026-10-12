# Probing a section-aligned merge: heading edits move a section's path

Learned in the TSK-042 review (Markdown unapply restore, round 1).

- A merge that lines sections up by heading path (`update::chunks` paths) must be probed with **heading edits**, not
  only body-line edits: rename a parent heading, change a heading's level, delete a heading line, edit the template's
  own heading. Each changes the path of that section and every subsection, so the side "loses" those places and
  gains "added" parts; arms that read "missing on a side" as "the user deleted it" then go wrong silently.
- TSK-042 r1 finding: renaming the user's own `# Project` to `# My project` left the template's appended
  `## Commands` section on disk as a clean `Restore` (the old whole-text line merge removed it).
- Compare every surprising result with the previous behaviour (`crate::merge::merge_lines(base, ours, theirs)`):
  a clean-but-wrong result where the old code conflicted or was right is a regression.
- How to probe without touching the worktree: `rsync -a --exclude target --exclude .git --exclude agents ./
  agents/reviewer/tmp-task/probe/`, add a test module there, then from the copy
  `CARGO_TARGET_DIR=$PWD/../target nix develop <worktree> --command cargo test -p ctxm-core --lib <filter>`
  (~25 s first build). Write results to a file, not stdout. No `python3` on the host: filter in Rust.
- Round 2 (b7c256f): a base part missing on the user's side now sends the whole text to the overlap-only line merge.
  The heading probe (rename, re-level, delete each heading line) then gave no wrong clean result. When judging "bad"
  cases, separate spacing-only differences (blank lines) from content ones: compare non-blank lines first.
