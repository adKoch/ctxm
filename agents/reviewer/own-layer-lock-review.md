# Reviewing the own layer and lock format 6 (TSK-167 review, 2026-11-18)

- The own layer lives in two places that must agree: `.ctxm/own.toml` (+ `.ctxm/own/<target>`) and the lock's `.`
  mark per file. Probe both mismatches: a lock with `.` but no `own.toml`, and an `own.toml` with no lock.
  In round 1, a missing `own.toml` read as an empty layer (no error) while a missing content was `MissingCopy`.
- A draft with no templates is valid (`Draft::validate`), so applying one leaves a lock with `templates = []` and
  files marked `.`. Every other path treats "no templates" as "not managed": `apply::plan_applying` takes the
  first-apply path and writes a fresh history (the `.` files drop out of the lock), `unapply::remaining` returns
  `None`, the CLI's update says nothing to update. Check any change that writes a lock for that state.
- Merged-tree checks: `git merge-tree --write-tree main <commit>`, then `git archive <tree> | tar -x` into
  `tmp-task/`. `nix develop` on that copy fails (flake not tracked by git); run the worktree's shell instead:
  `nix develop <worktree> --command bash -c "cd <copy> && cargo test ..."`. Plain `cargo test --workspace` fails
  `tests/e2e/tests/server_ui.rs` without the web build (use `scripts/check.sh`, or ignore those three).
- Settled in round 2 (b4ad0e98): `plan_draft` refuses a draft without templates (`PreviewError::NoTemplate`; a
  stored draft may still be empty), and `read_own_layer(files, &history)` makes a `.`-marked file the layer does
  not list `MissingCopy { copy: "own" }`. A plan that reads the own layer without the history skips that check.
