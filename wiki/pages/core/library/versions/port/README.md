---
covers: [crates/core/src/library/releases.rs, crates/core/src/library/releases/**, crates/core/src/library/tests/release_listing.rs]
reviewed: 2026-11-27
---
# The versions port

How the core learns which versions of a template are released, reads the library as it was at a version or a commit and stores a release: the ports `ReleaseStore` and `ReleaseWriter` and the core functions on top (REQ-010).

The version model (`../README.md`) is pure: a release's commit and release time reach the core only through this port. Its two traits sit beside `LibraryStore` and `LibraryWriter` (`../../storage-and-pins.md`), for the same adapter to implement; none does yet. The port follows `.claude/rules/multi-component.md` (rules 1, 4 and 11).

| Item | What it covers |
|---|---|
| `writes.md` | Storing a release: what `store_release` is given and does |
| `write-refusals.md` | Each `ReleaseError` and how it prints |
| `double.md` | `MemoryLibrary`, the in-memory library with a past |
| `extending/` | Reading order, using releases in core code, changing the port, what must not change |

## A release
`Release` is one released version of a template: its `version`, its `commit` (the full id of the library commit it marks) and `released_at` (a `ReleaseTime`). `rank()` is its place in the order.

## Reading: `ReleaseStore`
| Operation | Answers |
|---|---|
| `list_releases(template)` | every release of the template, one per version, in any order; empty when it has none, whether or not the library holds the template |
| `open_commit(commit)` | the library as it was at that commit, with the commit's full id (`LibraryAtCommit`); `None` when the library holds no commit with this id |

- A store lists only what it keeps under exactly `<template>@<version>`, as `TemplateReference::parse` reads it, compared as written: `Coding@9.0` is no release of `coding`. A text outside the grammar and a release of another template (`coding-extra@1.0` for `coding`) are left out, never repaired.
- A release that records no time of its own (a tag made by hand without one) has the time of the commit it marks. A release on anything but a commit is an error, never left out.
- `open_commit` takes a commit id as `open_at` does (`../../storage-and-pins.md`): 4 to 40 hex digits, either case. An abbreviation opens the one commit it fits and the answer names the full id, for a pin; one fitting several is refused as `OpenCommitError::Ambiguous` ("use more digits"), never a guess; a store that cannot answer gives `OpenCommitError::Store`. A branch, a tag (a release's own too) or a revision expression gives `None`.
- A template's name reaches the store only checked by `check_relative`: from a `TemplateReference` (`Releases::read`, `open_version`) or a `TemplateName` (`NewRelease`).

## On top of the port
The core orders the releases and resolves a version, so no adapter does and two adapters cannot disagree.
- `Releases::read(store, &reference)` holds the releases of the template the reference names, the latest first (`../README.md`, Order and latest): `latest()` is `None` for a template never released, `find(&version)` gives one release, `latest_first()` all of them.
- `find` takes the version as written: `2.1` does not find `2.1.0`, which is another version.
- `open_version(store, &reference)` is the library as it was when the referenced version was released: it finds the release and opens its commit. `None` means the template has no such version, or the reference names none: unreleased work is read from the library as it is now.
- A release whose commit the library does not hold is a `StoreError`. It is never read as a missing version, and never as the library as it is now.
- The port reports the commit a release names now. Per-template pins (planned) record that commit beside the version, so a release that later names another commit is refused as moved.

Tests: `crates/core/src/library/tests/release_listing.rs`.
