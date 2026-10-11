# Git library adapter probes (TSK-012 review)

Probe crate: `agents/reviewer/tmp-task/probe/` in the task worktree, depending on `ctxm-core`, `ctxm-library-git`
and `git2`; build odd trees directly with `repo.treebuilder(None)` + `insert(OsStr::from_bytes(name), oid, mode)`,
which writes entries the filesystem cannot (non-UTF-8 names, mode 160000 submodules, symlink blobs) without `git`.

What showed up, worth re-probing on any change to `crates/library-git`:
- `revparse_single` takes any revspec: `HEAD~1`, `@{0}` (reflog), `:/text` (commit-message search) all pin. A branch
  named like an abbreviated id (`8e6a021`) wins over the id: libgit2 tries full 40-hex, then describe, then refs,
  then the short id. An ambiguous short id and a 3-hex id both come back as "has no commit".
- `list_templates` returns raw tree names: ESC, newline and `trail.` pass; non-UTF-8 names (and their subtrees) are
  skipped. Compare with `check_relative`.
- `fragment_exists` on a 300 MB blob took 2.6 s: `find_blob` inflates the whole object just to answer existence.
- Staged (index) changes and later commits on the branch never show; `<repo>/.git` and bare repos open; a subdir
  of a repo does not (no parent search).
- `libz-sys` links zlib statically only because the dev shell has no `pkg-config`; with pkg-config and a system
  zlib it links `libz.so` dynamically (check `target/debug/build/libz-sys-*/output` for `static=z`).
- Licenses: `libgit2-sys` says "MIT OR Apache-2.0" in Cargo metadata, but the vendored C is GPLv2 + linking
  exception, with bundled xdiff (LGPL-2.1+, compiled unconditionally), PCRE2 (BSD), zlib, sha1dc and llhttp (MIT).
  Cargo-level license tools will not see this.
- zlib with pkg-config visible: inside `nix develop`, put a `pkg-config-wrapper` from `/nix/store` first on PATH and
  `PKG_CONFIG_PATH` at a `zlib-*-dev/lib/pkgconfig`, build into a separate `CARGO_TARGET_DIR`, then read
  `target/debug/build/libz-sys-*/output` and `readelf -d <test binary> | grep NEEDED`. An older commit can be built
  from `git archive <ref> | tar -x -C tmp-task/<dir>` without touching the worktree. Since TSK-012 round 2 the
  adapter turns on `libz-sys`'s `static` feature, and the output is `static=z` only.
- Reviewing a worker's `git merge main`: replay it read-only with `git merge-tree --write-tree <branch-parent>
  <main-parent>` and `git diff <that tree> <merge commit>`. The diff shows exactly the conflict resolutions and the
  follow-up edits. Then check `git merge-tree --write-tree --name-only main <merge>` for a clean merge into today's
  main.
- Git-less run: inside `nix develop`, rebuild PATH without every dir holding an executable `git`, then
  `cargo test -p ctxm-library-git --offline`.
