---
covers: [crates/library-git/**]
reviewed: 2026-10-12
---
# Git adapter probes

Worth re-probing on any change to `crates/library-git` (behaviour: `../core/library/storage-and-pins.md`). Probe crate
layout: `../development/working-in-worktrees.md`; depend on `ctxm-core`, `ctxm-library-git` and `git2`. Build odd trees
with `repo.treebuilder(None)` and `insert(OsStr::from_bytes(name), oid, mode)`: it writes entries a filesystem cannot
(non-UTF-8 names, mode 160000 submodules, symlink blobs) without `git`.

## Inputs
- `revparse_single` takes any revspec (`HEAD~1`, `@{0}`, `:/text` all pin). A branch named like an abbreviated id
  wins over the id: libgit2 tries 40 hex, then describe, then refs, then the short id. Ambiguous and 3-hex ids come
  back as "no commit". This is why `open_at` accepts only 4 to 40 hex digits.
- `list_templates` returns raw tree names: ESC, newline and `trail.` pass the tree; non-UTF-8 names and their subtrees
  are skipped. Compare with `check_relative`.
- `fragment_exists` on a 300 MB blob took 2.6 s when it used `find_blob` (which inflates the object); it must answer
  from the tree entry.
- Staged changes and later commits on the branch never show. `<repo>/.git` and bare repos open; a subdirectory of a
  repo does not (no parent search).
- Symlinks and submodules (mode 160000) as template files, fragments and path middles.

## Test environment
- **Without `git`:** inside `nix develop`, rebuild `PATH` without every directory holding an executable `git`, then
  `cargo test -p ctxm-library-git --offline`.
- **Static zlib:** `libz-sys` links statically only if the dev shell has no `pkg-config`, or its `static` feature is on
  (it is, since TSK-012 round 2). Check `target/debug/build/libz-sys-*/output` for `static=z` only, and
  `readelf -d <test binary> | grep NEEDED` for no `libz.so`. To test with pkg-config visible, put a
  `pkg-config-wrapper` from `/nix/store` first on `PATH`, set `PKG_CONFIG_PATH` to a `zlib-*-dev/lib/pkgconfig`, and
  build into a separate `CARGO_TARGET_DIR`. An older commit builds from `git archive <ref> | tar -x -C
  tmp-task/<dir>` without touching the worktree.

## Write path (`LibraryWriter`, TSK-022)
Behaviour: `../core/library/joining.md`. Build the states with `git2` and a temp dir, then compare `HEAD`, `statuses`
(untracked included) and a listing of the working tree before and after a refused copy.
- Paths already used: untracked file, staged file, file where a folder is needed, symlink (also dangling, also
  pointing outside) at a folder on the way, a template committed after the pin was taken.
- The user's own changes at other paths: edited tracked file, untracked folder, staged new file; all must survive
  with the same status lines.
- A plan the core did not compose: `../..`, an empty or absolute path, backslashes.
- A bare repository (`RepoBuilder::new().bare(true).clone(local_path, dir)` works without `git`): commit only.
- No `user.name` in any config: the committer falls back to `ctxm <ctxm@localhost>`.
- Also probed: index staged by another handle after the first load, `.git/index.lock` held, detached `HEAD`.
- Not probed: autocrlf or other filters (the blob in the commit is the raw bytes; the file on disk is raw too),
  executable bits (all copies are mode 100644), case-insensitive filesystems, a concurrent writer.
