---
covers: [crates/core/src/library/reading.rs, crates/core/src/library/flatten.rs, crates/core/src/library/flatten/**, crates/core/src/library/lineage/walk.rs, crates/core/src/library/entry.rs, crates/core/src/apply/fragments.rs, crates/core/src/library/copy/fragments.rs]
reviewed: 2026-11-27
---
# Links with a version

How flattening, the lineage and every reader of a flattened entry read a link that names a version (`link = "coding@2.0"`): as the library was at that release.

- **Rule (REQ-010 §2.3, A1.1):** a link names one released version of a template, or none.
- **Rule (REQ-010 §3):** a released version never changes when the library is edited.

| Item | What it covers |
|---|---|
| `extending.md` | The reading order; adding a reader of entries or a walk over links; tests; what must not change |

## Where a template is read
`reading.rs` decides it, for flattening (`flatten.rs`) and the lineage (`lineage/walk.rs`) alike: `locate_link` finds where, before the cycle and diamond checks, so a missing version is refused wherever its link is met; `open_linked` opens it only for a template the walk goes into.
- **A link with a version:** the library as it was at that release. `find_release` (the version as written, as `Releases::find` finds it, `../port/reading.md`) gives the release, `open_release` its content.
- **A link without a version:** where the template linking it was read. For a template the caller names (`flatten_list`'s names) that is the library as it is now; inside a template read at a release it is that release, so a release's plain links do not move either.
- The template's name is the part before the last `@` (`TemplateReference`, `../README.md`); its `template.toml`, whether its fragments exist and its links are read there.
- A name the caller passes is a name: `flatten_list` never reads one at a version.

## Where an entry is read
Each `FlatEntry` records `read_from`: `ReadFrom::Now`, or `ReadFrom::Release` with the link's reference and its `Release`, whose commit the template was read at. A reader opens it (`read_from.open(library)`) and reads the bytes, the executable mark and a directory fragment's files there:
- `apply/fragments.rs` `read`: apply, update, a draft's preview and apply, and the writers of each file;
- `copy/fragments.rs` `copy_all`: copy and compose. One fragment path read at two states is copied once when bytes and mark agree, refused (`ConflictingFragment`) when not.

An own entry is `Now`; the draft holds its content. When two entries settle into one, the winner keeps its own `read_from`.

## Refusals
- A version its template has no release of: `LibraryError::UnknownVersion` (``template `game` links `coding@9.9`, which is no release of `coding`; ...``), never the library as it is now. The lineage notes it as its problem.
- A release whose commit the library no longer holds: the store's error.
- A name before the version that `check_relative` refuses (`a/@2.0`): `EntryProblem::UnsafeLinkName`, naming the name and the version read; a plain link keeps `UnsafePath`.
- A template its release does not hold: `UnknownTemplate`, naming the link as written.

## Not yet
- A template reached twice is included once, by name, at the version met first; a cycle is found by name too (`coding@2.0` reached from inside `coding@1.0` is one). Two versions side by side (REQ-010 §2.4) change both.
- The preview, the lock and the plan identifier's entry fields do not name a version; the bytes read at a release do go into the identifier.

Tests: `crates/core/src/library/tests/versioned_links.rs` (flattening, the lineage, refusals), `versioned_link_problems.rs` (a missing version in a diamond or a cycle), `versioned_reads.rs` (apply, update, a draft's preview, copy, a path read at two states), on `ChangedSinceRelease` (`changed_since_release.rs`).
