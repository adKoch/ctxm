---
covers: [crates/core/src/library/reading.rs, crates/core/src/apply/fragments.rs, crates/core/src/library/copy/fragments.rs, crates/core/src/library/tests/changed_since_release.rs, crates/core/src/library/tests/versioned_links.rs, crates/core/src/library/tests/versioned_link_problems.rs, crates/core/src/library/tests/versioned_reads.rs]
reviewed: 2026-11-27
---
# Extending versioned links

Where to start reading how a link's version is followed, how to add a reader of flattened entries or a walk over links,
how to test one, and what a change must keep.

## Reading order
1. `crates/core/src/library/reading.rs`: `ReadFrom` and `ReadFrom::open`, then `Reading`, `LinkedReading`, `locate_link`
   and `open_linked`.
2. `flatten.rs`: `include_link`, where flattening calls `locate_link`, then `enters` (cycle, diamond), then
   `open_linked`; `entry.rs`: `EntryChecker`, which records `read_from` in each entry and checks a link's name (`link`).
3. `lineage/walk.rs`: `list_links` (`locate`, then the cycle) and `expand` (the diamond, then `open_linked`), the same
   order for the lineage.
4. `apply/fragments.rs` `read`, then `copy/fragments.rs` `copy_all`: the readers.
5. `crates/core/src/library/tests/changed_since_release.rs`, then `versioned_links.rs`, `versioned_link_problems.rs` and
   `versioned_reads.rs`; each test opens with the break it catches.

## Adding a reader of flattened entries
A function that reads an entry's content (bytes, executable mark, a directory's files) takes the `Library`
(`../port/extending/core-code.md`) and opens each entry where it was read:
1. `let content = entry.read_from.open(library)?;` then read from `content.store()`, as `apply/fragments.rs` `read`
   does.
2. Its helpers take that `&dyn LibraryStore`; none takes `library.store` for a template's entry.
3. An own entry (`FlatEntry::is_own`) is read from the draft, as `update/whole.rs` `read_fragments` does.

**Worked example:** `copy_all` is the second reader. It reads like `read`, and keeps each pair of path and `read_from`
once (`used`), so the same path read at two states is compared, not dropped.

## Adding a walk over links
A new walk over `template.toml` links (a status, a check) reads each link where flattening does:
- check the link with `EntryChecker::link`, which gives the `TemplateReference` and refuses as flattening refuses;
- find where it is read with `locate_link(library.releases, &reference, linker.from)` before any cycle or diamond check;
  `None` is the version its template has no release of, which the walk refuses or notes as `UnknownVersion`;
- then open it with `open_linked(library, from, linker)`, only for a template it goes into, and walk the template in
  `reading()`.
- go into each layer once, keyed by `LayerKey::of(name, &from)`, never by name (`../two-versions/extending/README.md`).

## Testing
- `ChangedSinceRelease::new()` is a library where `coding` was released at 2.0 and every file, the mark, the directory
  and the links changed since; `library()` hands it to the core. `with_template(name, text)` adds a template now. `game`
  links `coding@2.0`, `plain` links `coding`, `ahead` links `coding@9.9`.
- `released_targets()` and `released_copies()` are what a reader must give at 2.0, as `ReadFile`s; `at_release()` is the
  `read_from` of 2.0's entries.
- A new reader gets a test in `versioned_reads.rs` comparing its files with `released_targets()`.

## What must not change
- No fallback: a version without a release is refused, never read as the library is now; a lost release commit is the
  store's error.
- Only `reading.rs` decides where a link is read; flattening and the lineage both call `locate_link` before their cycle
  and diamond checks, so they agree on whether a template is broken (`versioned_link_problems.rs`).
- An entry read at a release keeps the release's commit; a reader opens that commit and never looks the version up
  again, so a tag moved between planning and reading cannot mix two states.
- `read_from` takes no part in which entries are the same (fragment and target, REQ-010 k).
