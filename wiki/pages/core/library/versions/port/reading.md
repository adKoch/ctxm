---
covers: [crates/core/src/library/releases/store.rs, crates/core/src/library/releases/listing.rs, crates/core/src/library/tests/release_listing.rs]
reviewed: 2026-11-29
---
# Reading releases

`ReleaseStore`, the read side of the versions port, and the core functions on top of it that order releases and resolve
a version.

## `ReleaseStore`
| Operation | Answers |
|---|---|
| `list_releases(template)` | every release of the template, one per version, in any order; empty when it has none, whether or not the library holds the template |
| `list_all_releases()` | every release of every template from one reading of the store, each template answered as `list_releases` answers it (`listing-all.md`) |
| `open_commit(commit)` | the library as it was at that commit, with the commit's full id (`LibraryAtCommit`); `None` when the library holds no commit with this id |

- A store lists only what it keeps under exactly `<template>@<version>`, as `TemplateReference::parse` reads it,
  compared as written: `Coding@9.0` is no release of `coding`. A text outside the grammar and a release of another
  template (`coding-extra@1.0` for `coding`) are left out, never repaired.
- A release that records no time of its own (a tag made by hand without one) has the time of the commit it marks. A
  release on anything but a commit is an error, never left out.
- `open_commit` takes a commit id as `open_at` does (`../../git-library-adapter.md`): 4 to 40 hex digits, either case,
  read by the one check `history::is_commit_id`. An abbreviation opens the one commit it fits and the answer names the
  full id, for a pin; one fitting several commits is refused as `OpenCommitError::Ambiguous` ("use more digits"). A
  branch, a tag (a release's own too) or a revision expression gives `None`.
- A template's name reaches the store only checked by `check_relative`: from a `TemplateReference` or a `TemplateName`.

## On top of the port
The core orders the releases and resolves a version, so no adapter does and two adapters cannot disagree.
- `Releases::of_template(store, &template_name)` holds the releases of a template named on its own, as a whole, the
  latest first (`../README.md`, Order and latest): `latest()` is `None` for a template never released, `find(&version)`
  gives one release, `latest_first()` all of them. A `TemplateName` ending in `@<version>` (`team@2.0`) is that
  template, whose releases are `team@2.0@1.1` and the like. A caller holding a reference passes
  `TemplateName::of_reference(&reference)`, which drops its version and checks nothing again, as the release plan does.
- `find` takes the version as written: `2.1` does not find `2.1.0`, which is another version.
- `open_version(store, &reference)` is the library as it was when the referenced version was released: it finds the
  release and opens its commit. `None` means the template has no such version, or the reference names none: unreleased
  work is read from the library as it is now.
- A release whose commit the library does not hold is a `StoreError`. It is never read as a missing version, and never
  as the library as it is now. A commit pin a project wrote is refused naming its template (`commit-pins.md`).
- The port reports the commit a release names now. A project's version pin records that commit beside the version
  (`../../../history/version-pins/README.md`), so a release that later names another commit is refused as moved.

Tests: what the port answers, `crates/core/tests/contract/release_store/reads.rs`, on the double and on the adapter
(`extending/contract-cases.md`); the logic on top, `crates/core/src/library/tests/release_listing.rs`.
