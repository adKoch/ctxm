---
covers: [Cargo.lock, scripts/**, flake.nix]
reviewed: 2026-11-19
---
# Checking merges and builds from a worktree

How to check a hand-merged lock, replay a merge, read a merged file and probe from a copy, without a checkout; the
shell limits and probe crates are in `worktrees.md`.

- **Checking a hand-merged `Cargo.lock`:** inside `nix develop`, `cargo metadata --locked --offline` and
  `cargo build --locked --offline` fail if the lock would need rewriting. Compare `sha1sum Cargo.lock` before and
  after, and compare the new entries' versions and checksums with the branch's own lock (`git show <ref>:Cargo.lock`).
- **Replaying a merge read-only:** to review a worker's `git merge main`, run `git merge-tree --write-tree
  <branch-parent> <main-parent>` and `git diff <that tree> <merge commit>`: the diff is exactly the conflict
  resolutions and follow-up edits. Then `git merge-tree --write-tree --name-only main <merge>` shows whether it
  merges cleanly into today's main.
- **Reading a merged file without a checkout:** `git merge-tree --write-tree <main> <task-commit>` prints the merged
  tree id on its first line; `git show <tree>:<path>` shows a file two tasks both edited. If a task inserted a new
  `##` section, read the merged page: paragraphs after the insertion point now sit under the new heading.
- **Probe from a `git archive` copy inside a worktree:** `nix develop` refuses the copy's untracked `flake.nix`, so
  start the copy's own script inside the worktree's shell: `nix develop <worktree> -c <copy>/scripts/test.sh --crate
  <crate> --test <file>` (`../scripts/focused-tests.md`). The crate form asks for the built web UI, which an archive
  lacks: `ln -s <worktree>/web/dist <copy>/web/dist` first. Put `env CARGO_TARGET_DIR=<worktree>/target` before the
  script to reuse the build cache (seconds).
  A mutation check on a reviewed commit: `git archive <commit> | tar -x -C <scratchpad>/x`, edit there with `sed` (the
  host has no python3), then that run with `x` as the copy (about a minute).
  A copy without the forms (a commit before 0.8.1, or an archive without `scripts/`) has only the hand run, from
  the copy: `nix develop <worktree> -c env CARGO_TARGET_DIR=<worktree>/target cargo test -p <crate> --test <file>`,
  or for a test file of `scripts/`, `nix develop <worktree> -c node --test scripts/lib/tests/<file>`: read its TAP
  lines, not the exit code alone, for a file that ran no test passes.
  Outside the scripts, `cargo` runs only inside `nix develop -c`.
- **A check fails where the diff cannot reach (`check-notices` on a test-only change):** compare the branch base with
  `main`: `git log --oneline <base>..main`, `git merge-base --is-ancestor <fix> <base>`. A base without the fixing
  commit fails in the worktree and passes once merged: report it as non-blocking with that commit (TSK-052).
- **Probing the LGPL relink:** `nix build .#release-source` with an out-link in `ctxm/tmp/<task-name>/`, unpack the
  archive, change a file of the vendored libgit2 (`xdiff`), then an offline `cargo build` with an empty `CARGO_HOME`
  (`../packaging/README.md`, TSK-021).
