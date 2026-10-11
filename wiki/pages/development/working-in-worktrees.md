---
covers: [.gitignore, agents/**, Cargo.lock, scripts/**]
reviewed: 2026-10-12
---
# Working in task worktrees

Practical limits that cost earlier tasks minutes.

- **Shell:** the shell in an agent worktree refuses chained multi-command lines (`a && b`, `a; b`, pipes into
  redirects). Run one command per call; build files with Write or Edit rather than shell lines.
- **Temporary files:** an agent puts them in `agents/<role>/tmp-task/` only (git ignores it). Other places are not
  ignored: `agents/worker/*.log` is not, so keep logs out of `agents/<role>/`.
- **Probe crates:** to try a library or a handler quickly, make a crate in `agents/<role>/tmp-task/probe/` with its own
  `[workspace]` table and a copy of `Cargo.lock`, and run `cargo run --offline` inside `nix develop`.
- **Checking a hand-merged `Cargo.lock`:** inside `nix develop`, `cargo metadata --locked --offline` and
  `cargo build --locked --offline` fail if the lock would need rewriting. Compare `sha1sum Cargo.lock` before and
  after, and compare the new entries' versions and checksums with the branch's own lock (`git show <ref>:Cargo.lock`).
