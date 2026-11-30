---
covers: [crates/core/src/markdown/**, crates/core/src/unapply/restore.rs, crates/core/src/update/**]
reviewed: 2026-10-12
---
# Probing a section-aligned merge

Learned in the TSK-042 review (Markdown unapply restore). A merge that lines sections up by heading path
(`update::chunks`; `../../../core/formats/markdown/update.md`, `restore.md` there) must be probed with heading edits,
not only body-line edits.

- Edits to try: rename a parent heading, change a heading's level, delete a heading line, edit the template's own
  heading. Each changes the path of that section and of every subsection, so a side "loses" those places and gains
  "added" parts. An arm that reads "missing on a side" as "the user deleted it" then goes wrong silently.
- The TSK-042 round 1 finding: renaming the user's own `# Project` to `# My project` left the template's appended
  `## Commands` on disk as a clean `Restore`. Round 2 sends the whole text to the line merge when a part of the base
  is missing on the user's side; the same probe then gave no wrong clean result.
- Compare every surprising result with the whole-text line merge (`crate::merge::merge_lines(base, ours, theirs)`):
  a clean but wrong result where the line merge conflicted or was right is a regression. Compare non-blank lines
  first, so spacing-only differences are not taken for content ones.
- A clean unapply releases the file and deletes both stored copies, so a wrong clean result cannot be undone: check
  `.ctxm/` after every branch (`../history/update-probes.md`).
- Probing without touching the worktree: `rsync -a --exclude target --exclude .git --exclude agents ./
  ctxm/tmp/<task-name>/probe/`, add a test module in the copy, then `CARGO_TARGET_DIR=$PWD/../target nix develop
  <worktree> --command <copy>/scripts/test.sh --crate ctxm-core --lib <filter>` (about 25 s the first time; the
  copy's own form, `../../../development/git-work/recipes.md`). Write results to a file;
  there is no `python3` on the host, so filter in Rust.

## The restore matrix (TSK-042)
Originals with LF/CRLF, a BOM, no final break, front matter, no headings, times every fragment shape (section, lines
into one, preamble, subsection, replace). Body: edit and add lines around each original line; a clean result must be
the original with that edit. **Headings:** rename, re-level and delete each heading line; a clean result must be the
original with that edit, and every template heading edit must conflict.
