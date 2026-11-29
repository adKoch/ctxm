---
covers: [crates/core/src/library/handle.rs, crates/core/src/library/opened_once.rs, crates/core/src/library/releases/listing.rs, crates/core/src/library/releases/commit_pin.rs, crates/core/src/library/tests/memory_store.rs]
reviewed: 2026-11-29
---
# Using releases in core code

How a core function is given a library's releases, and how it reads a template at a version or at a commit.

## Where the releases go
- A function that flattens a template, builds a lineage or reads a flattened entry's fragments takes a `Library`
  (`handle.rs`): the `&dyn LibraryStore` and the `&dyn ReleaseStore` of one library together, in the place the store
  had. So does every function on the way to one, from the entry point down.
- The fragment readers are `apply/fragments.rs` `read`, `update/whole.rs` `read_fragments` and `copy/fragments.rs`
  `copy_all`: they read an entry's bytes, its executable mark and a directory fragment's files, each at the entry's
  `read_from` (`../../links/extending.md`). Their helpers take the `&dyn LibraryStore` opened there.
- An entry point makes it from its one adapter with `Library::of(&adapter)`; an overlay (an unsaved template, a copy's
  links) keeps the releases with `library.over(&overlay)`.
- A new path of that kind takes its `Library` from its caller and reads `library.releases`; it takes no parameter of its
  own for them. A struct holds only the half it reads.
- A function that only reads content and reaches none of these keeps `&dyn LibraryStore`.

## Reading at a version or a commit
- Name the template by a `TemplateReference` (`parse` or `at`), which checked the name, or, for a bare name that may end
  in `@<version>` (`team@2.0`, a template of that name), by a `TemplateName`: `open_version` takes a reference,
  `Releases::of_template` a template name.
- A list, the latest or one version: `Releases::of_template`. Never use `list_releases` as it comes: a store's order
  means nothing.
- Content at a version: `open_version`; refuse `None` where it is met, naming the template with its version. Content at
  a commit a template is pinned to: `CommitPin { template, commit, origin }` (its `open(store)` is crate-private,
  reached through `full_commit_id` and `apply::commit_pin`), which gives a `LibraryAtCommit` whose `commit` is the full
  id to record; its refusal names the template in the one wording (`../commit-pins.md`), so write no refusal of a commit
  pin of your own.
- A function that holds a `Release` and needs its content calls `open_release` (`listing.rs`, crate-wide); it does not
  list again.
- Many entries read from one state (a release, a commit): take the store from an `OpenedOnce`
  (`library/opened_once.rs`), which opens each `ReadFrom` once per call, as `apply/fragments.rs` `read` and `copy_all`
  do; never `ReadFrom::open` per entry.
- A function that asks about every template or link of a library (the status, `update --all`, the project status) reads
  through `read_listed_once(library, |library| ...)` at its entry point, which puts `ListedOnce` in front of the store
  (`listing-all.md`); the functions below it ask `library.releases` as ever.

## In a test
- No releases: `Library::of(&store)` with a `MemoryStore`, whose `ReleaseStore` has no release and no commit.
- With releases: `Library { store: &content, releases: &library }`, from a `MemoryStore` and
  `MemoryLibrary::new(content).with_release("coding", "2.0", 100)`, with `version("2.0")` from `version_support.rs`. A
  `MemoryLibrary` is not a `LibraryStore` (`../double.md`).
