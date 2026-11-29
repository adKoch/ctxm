---
covers: [crates/library-git/src/write.rs, crates/library-git/src/placement.rs, crates/library-git/src/workdir.rs]
reviewed: 2026-11-02
---
# Writing a copy in the git library

How `LibraryWriter::store_copy` works on `GitLibrary` (join by copy: `../joining.md`; probes:
`../../../testing/library-probes/git-writer-probes/README.md`). A template composed by link (`compose_link`) is the same
plan without fragments, stored the same way: one commit adding only its `template.toml` (tests:
`crates/library-git/src/tests/link_commit.rs`). Changing a template's description is a commit of the same shape:
`editing-descriptions.md`.

- The commit goes on the checked-out branch, parent = `HEAD` (which may be ahead of the pin; the pin does not
  move, reopen with the returned id). Its tree is `HEAD`'s tree plus the new files only.
- The new files are also written to the working tree and entered in the index, with the content of the commit, so
  `status` shows them clean. No other path or change of the user is touched.
- It refuses (`WriteError::Occupied`) when any new path is used in `HEAD`'s tree, in the index, or on disk (file,
  folder or symlink, even dangling), or has a file or symlink on the way; nothing is written through a symlink.
  Files use `create_new`. An unsafe path in a hand-made plan is `Failed`.
- Order: checks, tree objects, working-tree files, index, commit. Every write reads the index fresh from disk (the
  cached one never reloads), so staging done elsewhere survives. A failure after the files are placed removes them
  and the index entries, also from the cached copy; stray objects stay for gc. A moved `HEAD` is refused by libgit2.
- A bare repository gets the commit only. A detached `HEAD` is refused (`DetachedHead`). The committer is
  `repo.signature()`, or `ctxm <ctxm@localhost>`.
- **Modes (TSK-025):** each `NewFragment` carries `executable`, read from the source with
  `LibraryStore::is_executable` (git: mode 100755 in the pinned tree). The commit and the index get 100755 for
  executable files and 100644 for the rest, `template.toml` included. On disk every file follows the umask; an
  executable file also gets an execute bit wherever it has the read bit (as git's checkout does), so it is 755 at
  umask 022 and 700 at umask 077. Where the platform has no executable permission (not unix) the
  file is a plain file on disk; commit and index still carry 100755. The rule lives once in this adapter, in
  `workdir.rs`
  `make_executable`, which the authored-template save uses too (`crates/project-fs/src/mode.rs` holds the same rule
  for project files). Other permission bits are not carried. Two
  reads of one path with different bytes or mode are `ConflictingFragment`.
- A symlink, submodule or other non-file entry inside a fragment is refused when read or composed (`StoreError`),
  so nothing is written.
