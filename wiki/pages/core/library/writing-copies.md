---
covers: [crates/library-git/src/write.rs, crates/library-git/src/placement.rs, crates/library-git/src/workdir.rs]
reviewed: 2026-10-11
---
# Writing a copy in the git library

How `LibraryWriter::store_copy` works on `GitLibrary` (join by copy: `joining.md`; probes:
`../../testing/git-writer-probes.md`).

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
- **Limit:** copies are mode 100644: the model carries no file mode (scheduled before the apply task).
