---
covers: [crates/library-git/**]
reviewed: 2026-11-22
---
# Git adapter probes

Worth re-probing on any change to `crates/library-git` (behaviour: `../../core/library/storage-and-pins.md`). Probe crate
layout: `../../development/git-work/worktrees.md`; depend on `ctxm-core`, `ctxm-library-git` and `git2`. Build odd trees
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
- Mode 100755 entries (`is_executable`), and a symlink or submodule inside a directory fragment (a copy is refused).

## Test environment
- **Without `git`** (neither the adapter nor `ctxm` needs it at run time: `docs/setup.md`): inside
  `nix develop`, rebuild `PATH` without every directory holding an executable `git`, then
  `cargo test -p ctxm-library-git --offline`.
- **Static zlib:** `libz-sys` links statically only if the dev shell has no `pkg-config`, or its `static` feature is on
  (it is, since TSK-012 round 2). Check `target/debug/build/libz-sys-*/output` for `static=z` only, and
  `readelf -d <test binary> | grep NEEDED` for no `libz.so`. To test with pkg-config visible, put a
  `pkg-config-wrapper` from `/nix/store` first on `PATH`, set `PKG_CONFIG_PATH` to a `zlib-*-dev/lib/pkgconfig`, and
  build into a separate `CARGO_TARGET_DIR`. An older commit builds from `git archive <ref> | tar -x -C
  ctxm/tmp/<task-name>/<dir>` without touching the worktree.
- **Probing a write without adding tests** (a reviewer): a throwaway binary crate in `ctxm/tmp/<task-name>/probe/` (git-ignored)
  with its own `[workspace]`, path dependencies on `crates/core` and `crates/library-git`, `git2` with
  `vendored-libgit2`, `tempfile`, and a copy of the workspace `Cargo.lock`. Run it with
  `nix develop <worktree> --command bash -c "cd <probe> &&
  CARGO_TARGET_DIR=<probe>/target cargo run -q --offline -- <worktree>"`; the first build takes minutes. Delete `target/` afterwards. Cases for any new write: `git-writer-probes/README.md`.

## Version reads (REQ-010)
`ReleaseStore` on `GitLibrary` (`releases.rs`; contract: `../../core/library/versions/port/README.md`). Fixtures:
`../helper-tools.md`; tests: `tests/e2e/tests/git_adapter_release*.rs`, `git_adapter_commits.rs`.
- libgit2: beside one tag name git refuses (`coding@2.0^{}`, `..`, a space) `tag_names` is empty and `tag_foreach`
  stops, without an error. `references_glob("refs/tags/*")` lists all, nested too; its `names()` panics on a
  non-UTF-8 name. A tag file it cannot parse is never listed.
- Names: outside the grammar; `coding-extra@1.0`; `group/inner@1.0`; `team@2.0@1.1`; `coding@2.0` beside
  `coding@2.0/extra@1.0` (`release_packed`).
- Targets: a tree, a blob, a missing object, a symbolic reference (errors); a moved tag; no time (a light tag, no
  tagger line); a tag of a tag.
- `open_commit`: a branch, a tag, `HEAD~1`, a tag object's id (none; `open_at` takes the last); upper case; an
  ambiguous prefix.
- Reads write nothing: snapshot the repository folder.

Extending: read `releases.rs`, `releases/tag.rs`, `at_commit.rs`, `pin.rs`. A new unreadable target is a variant of
`tag::Unreadable`, a fixture in `release_tags/targets.rs` and an abuse test; a new read answers from `LibraryAt`.
Keep: a tag's name is read by `TemplateReference::parse` and compared, never matched by prefix or built from input;
no name is followed to a commit; a release marking no commit is an error, never left out.

The write path: `git-writer-probes/README.md`.
