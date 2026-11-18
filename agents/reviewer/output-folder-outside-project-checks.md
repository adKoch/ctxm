# Checking a command that writes into a folder outside the project (TSK-161 `draft show --out`)

Cases to walk through by hand for a "never inside the project" guard, and to ask tests for:
- a symlink outside the project pointing into it, with a missing folder below it (`$HOME/link/sub`): canonicalize
  the longest existing part, then join the rest;
- `..` below the existing part (cannot be resolved: refuse); `..` within the existing part (`proj/sub/..`: the
  kernel resolves it, canonicalize catches it);
- a dangling symlink in the chain: `fs::create_dir_all` fails on it (mkdir gives EEXIST, `is_dir()` is false), so
  nothing is written;
- `Path::starts_with` compares components, so `/proj2` is not inside `/proj`;
- `ProjectDir::write_all` rooted at the folder is all or nothing, but folders created before it (`create_dir_all`)
  stay when it fails.

Mutation check without touching the worktree (TSK-161 round 2): `git archive <commit> | tar -x -C <scratchpad>/x`,
edit there with `sed` (no python3 on the host), then
`nix develop <worktree> -c env CARGO_TARGET_DIR=<worktree>/target cargo test -p ctxm-e2e --test <file>` from `x`;
reusing the worktree's target keeps it to about a minute.
