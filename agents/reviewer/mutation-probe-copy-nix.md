# Mutation probes in a copy: run cargo through the worktree's dev shell

Found in TSK-032 review (2026-10-11).

- A copy made with `git archive HEAD | tar -x -C agents/reviewer/tmp-task/copy` cannot run `scripts/test.sh`: the
  copy's `flake.nix` sits in an untracked path of the worktree's git repository, and Nix refuses it.
- Works: from the worktree root,
  `nix develop --command bash -c "cd <copy> && CARGO_TARGET_DIR=<worktree>/target cargo test -p <package>"`.
  Reusing the worktree's `target/` keeps the probe to seconds.
- No `python3` on the host: apply mutations with `sed` or by `git show <base>:<file> > <copy>/<file>` (reverting whole
  files to the base commit is the quickest "old code with new tests" probe).
- `{:?}` and `ctxm_core::library::escaped` give the same text for every `&str` today, so a test that only swaps
  Debug for `escaped` cannot fail on the old code; only paths (`OsStr` Debug prints `\xFF`) and double escaping show a
  difference.
