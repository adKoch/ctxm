---
covers: [crates/library-git/src/write/author.rs, crates/library-git/src/write/author/**]
reviewed: 2026-11-02
---
# Storing an authored template in the git library

How `LibraryWriter::store_template(&plan, read_at)` works on `GitLibrary` (TSK-082; the plan: `authoring.md`; ADR-019
§2–3). Same shape as a description save (`library/editing-descriptions.md`): one commit on the checked-out branch.

## The commit
- Parent = the branch's tip, which must be `read_at` (full id), else `Stale` (`409 library-changed`). Detached
  `HEAD` is `DetachedHead`. A plan that `changes_nothing()` writes nothing and returns the tip (checked after
  `Stale`).
- Tree = the tip's tree with only the plan's paths changed: `local/templates/<name>/template.toml` (new, or an
  edit with `manifest_changed`), each `writes` file at `local/fragments/<path>` with mode 100755 or 100644, and each
  `removals` file removed. An edited `template.toml` keeps its committed mode. Message: `plan.message`.
- The working tree and the index follow, so `status` is clean afterwards. A removal also removes the folders it
  leaves empty, up to `local/fragments` (as git does). Executable files get an execute bit wherever they have the
  read bit, as for a copy (`library/writing-copies.md`); a file that turns plain loses all execute bits.
- A bare repository gets the commit only.

## Refusals (nothing written)
- `Unsaved(path)` (`409 unsaved-changes`) on any path the save touches:
  - a path the tip has: the index entry (stage 0) must be the committed id and mode, and the disk file the
    committed bytes, reached through no symlink, with the execute bit as committed (unix);
  - a new path: nothing in the index at it, on the way to it or below it, nor on disk (file, folder, symlink, even
    dangling). Folders on the way may exist.
  Disk bytes are compared raw, as in the description save: a checkout that a filter (autocrlf) rewrote reads as
  unsaved.
- A plan the core did not make: a name or path failing `check_storable`, a removal outside `<name>/`, a removal
  that is no regular file in the tip, or one path twice is `Failed("the plan is malformed: ...")`. An edit of a
  template without a regular `template.toml` is `UnknownTemplate`; a new template whose `template.toml` exists, or a
  new path the tip uses (also as a folder, a symlink, or with a file on the way), is `Occupied`.

## Order and undo
Checks (tip, then index and disk), blobs and tree, working tree, index, commit. Each index access reads it fresh
(`fresh_index`). If writing the files fails, what was done is undone; if staging or the commit fails, new files and
the folders made for them are removed, changed and removed files are written back with their committed bytes and
mode, and the index gets the tip's entries again (new paths removed). Stray objects stay for gc.

## Code
`write/author.rs` (the run), `write/author/changes.rs` (the plan's paths, shape checks), `write/author/tip.rs` (what
the tip holds), `write/author/worktree.rs` (unsaved checks, disk writes and undo). Shared with the other writes
(TSK-090): `placement()` (`placement.rs`, hash the bytes into a `Placement`), `make_executable` (`workdir.rs`, the
execute-bit rule) and `holds_committed` (`write/committed.rs`, index entry and disk bytes as committed).

## Tests
`crates/library-git/src/tests/author_commit.rs`, `author_refusals.rs`, `author_failures.rs` (support:
`author_support.rs`, with a `snapshot` of `HEAD`, index, status and files). Probed there: a held `.git/index.lock`,
a held branch ref lock (commit fails after the files were written), detached `HEAD`, another handle staging after
the first index load, `core.autocrlf=true` with a CRLF fragment (status clean), modes under umask 022, 002 and 077,
a bare clone. E2e: `tests/e2e/tests/library_author.rs` (stored, then `ctxm templates` and `ctxm show`).
