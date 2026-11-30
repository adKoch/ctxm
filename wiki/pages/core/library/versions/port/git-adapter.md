---
covers: [crates/library-git/src/releases.rs, crates/library-git/src/releases/**, crates/library-git/src/library_at.rs, crates/library-git/src/pin.rs, crates/library-git/src/write/release.rs, crates/library-git/src/write/release/**]
reviewed: 2026-11-28
---
# The versions port on git

How `GitLibrary` implements `ReleaseStore` and `ReleaseWriter` (`reading.md`, `writes.md`); the probes are
`../../../../testing/library-probes/version-read-probes.md` and
`../../../../testing/library-probes/git-writer-probes/releases.md`.

## Reading
- A release is the tag `<template>@<version>`, read from every tag of the repository, nested ones too, whatever commit
  the library is pinned to. Tag names and what they point to are input from outside: any git user can make, move or
  forge one.
- A name is read only by `TemplateReference::parse` and compared as written. A tag whose name git refuses as a tag is
  never a release: the listing leaves it out before reading it. Another tag is left out, never repaired.
- A tag marks a commit when it is light (the tag is the commit's id) or annotated (a tag object, or a row of them,
  ending at a commit). Anything else is an error that names the tag: a tree or blob, a missing or unreadable object, a
  symbolic reference (it would move), a tag file git cannot read. A damaged tag file is never read as no release:
  libgit2's listing skips it, so each tag file is found and looked up by its name.
- The release time is the one an annotated tag records; a light tag, or a tag object without a tagger line, has the time
  of its commit.
- `LibraryAt` reads one commit as a library by the rules the pin is read by: committed content only, no symlink
  followed. The pin and a version use it alike.
- `open_commit` and `open_at` (the pin) find their commit by one rule (`pin.rs`, `commit_with_id`): a full id or an
  abbreviation of 4 or more digits (`history::is_commit_id`), ambiguous only when it fits several commits; objects of
  other kinds sharing it are ignored. The id of an annotated tag object, a tag name or a branch opens nothing: `None`
  from `open_commit`, `UnknownCommit` from `open_at`.
- `list_releases` and `list_all_releases` are one reading of the tags (`releases/listing.rs`), for one template or for
  every template: the tag files git cannot read, then each tag git lists, read once. A release that cannot be read is
  its own template's error. When `packed-refs` cannot be read, a listing answers git's failure to list the tags, not a
  tag's; libgit2 reports it once per opened repository, so each listing opens its own (`listing-all.md`).
- No read writes anything, not even in the repository.

## Writing
- `store_release` makes one commit on the branch checked out and the annotated tag `<template>@<version>` on it,
  carrying the release time from the system clock. The pin does not move. Both or neither (`writes.md`).
- The tag's name is checked first (`write/release/naming.rs`): git's rules for a tag name, a version already tagged, and
  a name that sits beside another tag, which git cannot hold as a file and a folder (`UnusableName`,
  `write-refusals.md`). The one rule for "is this tag a release" is `releases::release_named`, for the listing and the
  write alike.
- The objects are written first, on no reference; the working tree and the index get the new text; the tag and then the
  branch move last (`write/release/publish.rs`). A failure takes the tag away. When that fails too the answer is
  `ReleaseError::Unfinished`, naming the tag or the `template.toml` that is left.
- A tag is never moved or replaced, and a tag made by hand outside ctxm moves no identifier (the owner accepted this,
  Q-O11).
