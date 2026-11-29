---
covers: [crates/core/src/update/scope.rs, crates/core/src/status/versions.rs, crates/core/src/library/releases/all.rs, crates/core/src/library/releases/listed_once.rs, crates/core/src/library/status.rs, crates/library-git/src/releases/listing.rs, crates/core/src/library/tests/library_status/one_listing.rs, crates/library-git/src/tests/all_releases.rs]
reviewed: 2026-11-29
---
# Listing every template at once

How a caller that asks about many templates reads a store's releases once: `list_all_releases`, `AllReleases` and
`ListedOnce`.

## Why
A store answers `list_releases(template)` by walking all its releases; the git adapter reads every tag. The library
status asks for every template, for each link without a version and for linked templates the library no longer holds, so
without one listing it walks the tags once per question.

## `list_all_releases` and `AllReleases`
- `ReleaseStore::list_all_releases()` is one reading of the store for every template. It fails only where every
  `list_releases` would: the store cannot list its releases at all.
- `AllReleases::of(template)` is what `list_releases(template)` answers: the template's releases in any order, empty for
  a template with none, or the error of its first release that cannot be read. One template's error is no other's.
- A store fills it with `add(template, read)`, once per release it reads, an error included; after its first error a
  template keeps that error alone.

## `ListedOnce`
- `ListedOnce` (crate-wide, `releases/listed_once.rs`; a caller uses `read_listed_once`) is a `ReleaseStore` in front of
  a store: every `list_releases` is answered from one `list_all_releases`, read when the first question comes, so a
  caller that asks nothing reads nothing. `open_commit` goes to the store.
- It lives for one read of the library: a release stored after the first listing is not seen. A function that plans a
  write and then stores does not keep one across the write.
- `library_warnings` puts one in front of `library.releases` and passes that `Library` on (`../status.md`). Everything
  below it, `Releases::of_template`, `changed_since`, `open_release`, asks as before and is answered from the one
  listing: the same warnings, the same errors at the same template.
- A new caller that asks about many templates does the same: `Library { releases: &listed, ..library }`. One that asks
  about one template keeps `list_releases`.

## On git
`releases/listing.rs` reads the tags once for either question (`git-adapter.md`): `Asked::Template` leaves out the tags
of other templates before reading them, `Asked::Every` reads each release's tag once. One reading opens the tag folder
twice: the walk for tag files git cannot read, and git's own listing of references.

## Tests
- Both sides: `every_template_is_listed_at_once_as_it_is_listed_alone` (`extending/contract-cases.md`).
- Core: `the_status_lists_the_stores_releases_once_for_all_its_warnings` (`tests/library_status/one_listing.rs`), with a
  store that counts its listings.
- Core: the status ends with the store's words, and with one template's own words, when the one listing fails
  (`a_store_that_cannot_list_its_releases_ends_the_status_with_its_words`,
  `a_templates_own_unreadable_release_ends_the_status_with_its_words`).
- Core: `update --all` (`UpdateScope::Every`) and the project status (`project_versions`) put `ListedOnce` in front of
  the store too, as `library_warnings` does; one-template updates keep their own listing
  (`update/tests/listed_once.rs`).
- Adapter (`crates/library-git/src/tests/all_releases.rs`, its damaged tags written by hand):
  - `a_release_that_cannot_be_read_fails_its_own_template_alone_as_its_own_listing_does`: a tag on a blob and a damaged
    tag file;
  - `a_damaged_tag_where_git_cannot_list_the_tags_fails_its_listing_as_the_tags_unlisted`: a damaged tag file and a
    `packed-refs` git cannot read. One template's listing names git's failure to list the tags, as the listing of every
    template does, not the damaged tag. libgit2 reports that `packed-refs` only to the first listing of an opened
    repository, so each listing opens its own.
