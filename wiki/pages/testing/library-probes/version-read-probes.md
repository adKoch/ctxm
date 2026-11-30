---
covers: [crates/library-git/src/releases.rs, crates/library-git/src/releases/**, crates/library-git/src/library_at.rs, crates/library-git/src/pin.rs, tests/e2e/tests/git_adapter_release*.rs, tests/e2e/tests/git_adapter_commit*.rs]
reviewed: 2026-11-27
---
# Version read probes

What to probe when `ReleaseStore` on `GitLibrary` changes (REQ-010): how releases are listed from git tags and how a
commit is opened.

Contract: `../../core/library/versions/port/reading.md`; behaviour: `../../core/library/versions/port/git-adapter.md`.
Fixtures: `../helper-tools/tools.md`; tests: `tests/e2e/tests/git_adapter_{release,commit}*.rs`.
- libgit2: beside one tag name git refuses (`coding@2.0^{}`, `..`, a space) `tag_names` is empty and `tag_foreach`
  stops, silently. A tag whose name git refuses is no release, so the listing leaves it out before reading it.
  `references_glob("refs/tags/*")` lists all, nested too; its `names()` panics on a non-UTF-8 name. It skips a tag file
  it cannot parse, listing a packed line of that name; `find_reference` reports it.
- Names: outside the grammar; `coding-extra@1.0`; `group/inner@1.0`; `team@2.0@1.1`; `coding@2.0` beside
  `coding@2.0/extra@1.0` (`release_packed`).
- Targets: a tree, a blob, a missing or broken object, a damaged tag file, a symbolic reference (errors); a moved tag;
  no time (a light tag, no tagger line); a tag of a tag.
- `open_commit`: a branch, a tag, `HEAD~1`, a tag object's id (none); upper case; an abbreviation of two commits
  (error), of blobs only (none), of a commit and a blob (the commit).
- No read or refusal writes: `snapshot_of` the folder.

Extending: read `releases.rs`, `releases/*.rs`, `library_at.rs`, `pin.rs`. A new unreadable target is a variant of
`tag::Unreadable`, a `release_tags/` fixture and a refusal test; a new read uses `LibraryAt`. Keep: names read by
`TemplateReference::parse` and compared, never by prefix; no name followed to a commit.
