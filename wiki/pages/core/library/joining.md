---
covers: [crates/core/src/library/**, crates/library-git/src/write.rs, crates/library-git/src/placement.rs, crates/library-git/src/workdir.rs]
reviewed: 2026-10-12
---
# Joining templates

Approved design (ADR-003). Join by link and the flattened preview are built (TSK-010; details and the position of
overridden entries in `template-toml.md`); join by copy is built (TSK-022). Joining makes a new template from
others.

## By link
The new template references its sources and follows their updates.
- **Rule (ADR-003):** cycles are rejected.
- **Rule (ADR-003):** a source reached twice (a diamond) is included once.
- **Rule (ADR-003):** the new template's own entries override linked ones.

## By copy
The new template owns copies of its sources' fragments and never follows the sources (ADR-003).
- **Rule (ADR-003):** the copy records where it came from in `forked-from` and is never updated from it.
- **`forked-from`:** an array of `"<template>@<commit>"`, one per source in copy order, in `[template]`; the commit
  is the pinned library commit the sources were read at. A template not made by copy has none (`Manifest::forked_from`
  is an empty `Vec`). Flattening ignores it.
- **Content:** `compose_copy(store, &CopyRequest { name, sources, commit })` flattens a virtual template that
  links the sources in order, so the copy has exactly the entries (order, targets, merge types, `render`) and merged
  variables that linking them gave; the new `template.toml` has no `link`. A source named twice, no source, a
  taken or non-canonical name, a missing or broken source are `CopyError`s; nothing is composed.
- **Fragments:** a copied fragment lives at `<new template name>/<source fragment path>` in the fragments folder,
  so names cannot collide with the originals and two copies never share a file. A directory fragment (a skill) is
  copied file by file (`LibraryStore::list_fragment_files`). Composing refuses a destination that the pinned library
  already uses, or that has a file on the way.
- **Result:** a `CopyPlan` (template name, `template.toml` text, `NewFragment`s, commit message "Copy a, b into
  template n"). The core writes nothing; the port `LibraryWriter::store_copy(&plan)` does.

### Writing in the git library (`GitLibrary`)
- The commit goes on the branch `HEAD` points to, parent = `HEAD` (which may be ahead of the pin; the pin does not
  move, reopen with the returned id). Its tree is `HEAD`'s tree plus the new files only.
- The new files are also written to the working tree and entered in the index, with the content of the commit, so
  `status` shows them clean. No other path, staged change or untracked file is touched.
- It refuses (`WriteError::Occupied`) when any new path is used in `HEAD`'s tree, in the index, or on disk (file,
  folder or symlink, even dangling), or has a file or symlink on the way; nothing is written through a symlink.
  Files are created with `create_new`. An unsafe path in a hand-made plan is `Failed`.
- Order: checks, tree objects, working-tree files, index, commit. A failure after the files are placed removes them
  and the index entries; unreferenced objects stay in the object store for gc. If another process moves `HEAD`
  meanwhile, libgit2 refuses the commit and everything is rolled back.
- A bare repository gets the commit only. The committer is `repo.signature()`, or `ctxm <ctxm@localhost>` when git
  has no user configured.

## Flattened preview
- **Rule (ADR-003):** the flattened result of a template (everything resolved, in order) can be previewed before
  applying. It is essential for long link chains.

## Sharing between projects
Related projects (for example a game and its art project) share through a shared template, never project-to-project
links.
- **Rule (ADR-003):** data flows only library to projects.

Variable precedence across joined templates: `../rendering/README.md`.
