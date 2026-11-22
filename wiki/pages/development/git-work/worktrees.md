---
covers: [.gitignore, ctxm/tmp/**, Cargo.lock, scripts/**]
reviewed: 2026-11-22
---
# Working in task worktrees

Practical limits that cost earlier tasks minutes. Merge, lock and archive recipes: `recipes.md`.

- **Shell:** the shell in an agent worktree may refuse chained multi-command lines (`a && b`, `a; b`, pipes into
  redirects, a heredoc plus another command); the 0.8 items' shells ran all of them, so try the plain form first and fall
  back if refused. Then run one command per call; build files with Write or Edit rather than
  shell lines. It also refuses `sed` and `xargs` given a glob or a computed argument; `find ... -exec sed -i ... {} +`
  works. A script run with a shell variable in its arguments or environment
  (`PATH="$dir:$PATH" scripts/install.sh "$dir"`), or `git` chained with other steps, is refused too: write literal paths,
  run `git` alone, or put the steps in a script file under `ctxm/tmp/<task-name>/` (TSK-110). A worktree-isolated tester cannot `git clone` or `git -C` into the
  scratchpad.
- **No python:** `python3` is on neither the host nor the `nix develop` shells; probe scripts use `awk` or `perl`.
- **Temporary files:** an agent puts them in its task folder `ctxm/tmp/<task-name>/` only (git ignores it); create the
  folder yourself in a fresh worktree (`mkdir -p`). Other places are not
  ignored: a log elsewhere in the tree is not, so keep logs in the task folder or `.cache/`.
- **Probe crates:** to try a library or a handler quickly, make a crate in `ctxm/tmp/<task-name>/probe/` with its own
  `[workspace]` table, a copy of `Cargo.lock` and `ctxm-core = { path = "../../../../crates/core" }`. From inside the
  probe run `nix develop <worktree> --command env CARGO_TARGET_DIR=$PWD/target cargo run --offline -q`; its own target
  dir leaves the worktree's build cache untouched (under a minute). Worth probing on a Markdown handler change: a CRLF
  file with an LF fragment, a BOM before the first heading, a last section without a final line break, a fragment's
  level-1 section.
- **`web/node_modules` in a worktree:** a fresh worktree has none; any web script links it from the dev shell
  (`../web/README.md`), so do not copy or install one. A Vite dev server started by hand binds a port: stop it by its
  PID (`ss -ltnp` shows it), never by name.
- **Crate registry cache:** it may lack newer crates, so a new dependency can need network to fetch (`--offline`
  fails until the crate has been fetched once).
- **Reviewing a branch that merged `main`:** `git diff main...HEAD` shows only the task's own changes; `git show
  <merge> -- <file>` prints the combined diff (`diff --cc`) with two mark columns showing which side each line came
  from, which is how a conflict's resolution is read. Count words (`wc -w`) of conflicted wiki pages after the merge:
  both sides may have grown them (TSK-147).

## Files only one item changes at a time
A merge keeps both sides of text; these need care when two items run together: `Cargo.lock` and `web/package-lock.json` (replay the merge, `recipes.md`), `THIRD-PARTY-NOTICES` (regenerate with `scripts/notices.sh` after the merge, never merge by hand), `docs/api/openapi.yaml` with `docs/cli.md` (a new word touches both, `../../architecture/shared-words.md`), and the `[workspace.dependencies]` table. Code scopes never overlap.

## Colliding checks
Each worktree has its own `.cache/`, so logs do not collide; the server tests start `ctxm serve --port 0` (a free port) and every test works in a temporary home. A hand-started Vite server binds a port: stop it by its PID. Several `cargo` runs in one worktree wait on each other for the build lock.
