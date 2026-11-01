# Probing the git writer without touching the worktree (TSK-070 review)

- A reviewer may not add tests to the crate, but can probe `GitLibrary` writes from a throwaway binary crate in
  `agents/reviewer/tmp-task/probe/` (ignored by git): its own `[workspace]` table, path dependencies on
  `crates/core` and `crates/library-git`, `git2 = { version = "0.20", default-features = false, features =
  ["vendored-libgit2"] }`, `tempfile = "3"`, and a copy of the workspace `Cargo.lock`.
- Run: `nix develop <worktree> --command bash -c "cd <probe> && CARGO_TARGET_DIR=<probe>/target cargo run -q
  --offline -- <worktree>"`; the fixtures are `tests/fixtures/library/{templates,fragments}` copied to `local/`.
  First build takes a few minutes (vendored libgit2). Delete `target/` afterwards.
- Probes worth running for any new write: `.git/index.lock` held (fails, file and index unchanged, a later write
  works), another handle staging a path after the first load (stays staged), detached HEAD, an executable file
  (mode kept on disk and in the tree), `core.autocrlf=true` (status clean), a committed symlink at the path.
- TSK-070 result: all held; a committed symlinked `template.toml` gave `Failed` (500). Since TSK-076 it is
  `UnknownTemplate`, covered by a unit test in `crates/library-git/src/tests/describe.rs`.
