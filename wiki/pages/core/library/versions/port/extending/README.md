---
covers: [crates/core/src/library/releases.rs, crates/core/src/library/releases/**, crates/core/src/library/tests/memory_library.rs, crates/core/src/library/tests/release_listing.rs, crates/core/src/library/tests/release_writing.rs, crates/core/tests/contract/release_store/**]
reviewed: 2026-11-28
---
# Extending the versions port

Where to start reading the versions port, where its pages on using and changing it are, and what a change must keep.

| Item | What it covers |
|---|---|
| `core-code.md` | Using releases in core code: where a `Library` goes, reading at a version or a commit, in a test |
| `port-changes.md` | Adding an operation or a refusal to the port |
| `contract-cases.md` | The contract cases the double and the adapter both run: how they are shared, adding a case, a side, the next port |

## Reading order
1. `crates/core/src/library/releases.rs`: `Release`.
2. `releases/store.rs`: `ReleaseStore`; each operation's doc comment is its contract. `releases/all.rs`: `AllReleases`,
   every template's releases from one reading.
3. `releases/listing.rs`: `Releases` and `open_version`, the logic on top of the port; `releases/listed_once.rs`:
   `read_listed_once` (and the private `ListedOnce` behind it), one listing for a caller that asks about many templates.
4. `releases/writer.rs`: `ReleaseWriter`, `NewRelease`, `ReleaseError`; `releases/template_name.rs`: `TemplateName`, the
   checked name a `NewRelease` holds.
5. `library/handle.rs`: `Library`, the two read ports a core function is given (`core-code.md`).
6. `crates/core/tests/contract/release_store/`, the contract cases both sides run (`contract-cases.md`), then
   `tests/memory_library.rs`, the double (its write side in `memory_library/storing.rs`), `tests/release_listing.rs` and
   `tests/release_writing.rs`; each test opens with the break it catches.

## What must not change
- The port orders nothing and resolves nothing: the order and the latest are `Releases`, a version's commit is
  `open_version`.
- `open_commit` follows no name that can move, a release's tag included (ADR-005). A commit id is what
  `history::is_commit_id` reads as one: the double and every adapter call it, none repeats it.
- `list_all_releases` answers for each template what `list_releases` answers, its error included: one template's
  unreadable release never fails another.
- No fallback: a version that is not listed is `None`, a listed one whose commit is missing is an error. Neither reads
  the library as it is now.
- `find` compares versions as written.
- A version a template has is never stored again, and a failed write leaves nothing.
- `WriteError` gets no variant for a release (`../writes.md`).
- The port's traits get no default method bodies: an adapter that cannot answer must not compile.
- The double keeps the contract and nothing more; it never knows git's rules for names. What the port answers is checked
  by the shared contract cases, never by a test of one side alone.
- The version model stays pure (`../../extending.md`).
