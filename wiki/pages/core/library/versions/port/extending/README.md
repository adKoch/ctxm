---
covers: [crates/core/src/library/releases.rs, crates/core/src/library/releases/**, crates/core/src/library/tests/memory_library.rs, crates/core/src/library/tests/release_listing.rs, crates/core/src/library/tests/release_writing.rs]
reviewed: 2026-11-27
---
# Extending the versions port

Where to start reading the versions port, where its pages on using and changing it are, and what a change must keep.

| Item | What it covers |
|---|---|
| `core-code.md` | Using releases in core code: where a `Library` goes, reading at a version or a commit, in a test |
| `port-changes.md` | Adding an operation or a refusal to the port |

## Reading order
1. `crates/core/src/library/releases.rs`: `Release`.
2. `releases/store.rs`: `ReleaseStore`; each operation's doc comment is its contract.
3. `releases/listing.rs`: `Releases` and `open_version`, the logic on top of the port.
4. `releases/writer.rs`: `ReleaseWriter`, `NewRelease`, `ReleaseError`; `releases/template_name.rs`: `TemplateName`, the checked name a `NewRelease` holds.
5. `library/handle.rs`: `Library`, the two read ports a core function is given (`core-code.md`).
6. `tests/memory_library.rs`, the double (its write side in `memory_library/storing.rs`), then `tests/release_listing.rs` and `tests/release_writing.rs`; each test opens with the break it catches.

## What must not change
- The port orders nothing and resolves nothing: the order and the latest are `Releases`, a version's commit is `open_version`.
- `open_commit` follows no name that can move, a release's tag included (ADR-005).
- No fallback: a version that is not listed is `None`, a listed one whose commit is missing is an error. Neither reads the library as it is now.
- `find` compares versions as written.
- A version a template has is never stored again, and a failed write leaves nothing.
- `WriteError` gets no variant for a release (`../writes.md`).
- The port's traits get no default method bodies: an adapter that cannot answer must not compile.
- The double keeps the contract and nothing more; it never knows git's rules for names.
- The version model stays pure (`../../extending.md`).
