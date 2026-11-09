---
covers: [.gitignore, agents/**, Cargo.lock, scripts/**]
reviewed: 2026-10-31
---
# Working in task worktrees

Practical limits that cost earlier tasks minutes.

- **Shell:** the shell in an agent worktree refuses chained multi-command lines (`a && b`, `a; b`, pipes into
  redirects, a heredoc plus another command). Run one command per call; build files with Write or Edit rather than
  shell lines. It also refuses `sed` and `xargs` given a glob or a computed argument; `find ... -exec sed -i ... {} +`
  works.
- **Temporary files:** an agent puts them in `agents/<role>/tmp-task/` only (git ignores it); create the
  folder yourself in a fresh worktree (`mkdir -p`). Other places are not
  ignored: `agents/worker/*.log` is not, so keep logs out of `agents/<role>/`.
- **Probe crates:** to try a library or a handler quickly, make a crate in `agents/<role>/tmp-task/probe/` with its own
  `[workspace]` table, a copy of `Cargo.lock` and `ctxm-core = { path = "../../../../crates/core" }`. From inside the
  probe run `nix develop <worktree> --command env CARGO_TARGET_DIR=$PWD/target cargo run --offline -q`; its own target
  dir leaves the worktree's build cache untouched (under a minute). Worth probing on a Markdown handler change: a CRLF
  file with an LF fragment, a BOM before the first heading, a last section without a final line break, a fragment's
  level-1 section.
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
- **`web/node_modules` in a worktree:** a fresh worktree has none; any web script links it from the dev shell
  (`web-toolchain.md`), so do not copy or install one. A Vite dev server started by hand binds a port: stop it by its
  PID (`ss -ltnp` shows it), never by name.
- **Crate registry cache:** it may lack newer crates, so a new dependency can need network to fetch (`--offline`
  fails until the crate has been fetched once).
- **Probe from a `git archive` copy inside a worktree:** `nix develop` refuses the copy's untracked `flake.nix`; run
  `nix develop -c bash -c "cd <copy> && cargo test ..."` from the worktree root instead. Add
  `CARGO_TARGET_DIR=<worktree>/target` to reuse the build cache (seconds).
- **A check fails where the diff cannot reach (`check-notices` on a test-only change):** compare the branch base with
  `main`: `git log --oneline <base>..main`, `git merge-base --is-ancestor <fix> <base>`. A base without the fixing
  commit fails in the worktree and passes once merged: report it as non-blocking with that commit (TSK-052).
- **Probing the LGPL relink:** `nix build .#release-source` with an out-link in `tmp-task`, unpack the archive,
  change a file of the vendored libgit2 (`xdiff`), then an offline `cargo build` with an empty `CARGO_HOME`
  (`packaging/README.md`, TSK-021).
