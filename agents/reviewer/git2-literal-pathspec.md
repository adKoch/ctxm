# git2 statuses with a literal pathspec (TSK-043 review, 2026-10-12)

- `StatusOptions::disable_pathspec_match(true)` with a folder pathspec still takes in every file under that folder
  (libgit2 hands literal pathspecs to the iterator's path list, which matches directory prefixes), also when the
  folder name holds `*`, `?` or `[`. A sibling `ab` is not matched by `a` or `a*`. Probed with unit tests in a
  scratch copy: tracked edit and untracked file inside `a*`, `a?`, `[ab]` count; edits in `ab`, `abc` do not.
- Probe without touching the worktree: `git archive HEAD | tar -x -C <scratch>`, append tests there, run
  `CARGO_TARGET_DIR=<worktree>/target nix develop <worktree> --command cargo test -p ctxm-cli <filter>` (~10 s).
