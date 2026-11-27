---
covers: [crates/core/src/library/handle.rs, crates/core/src/library/releases.rs, crates/core/src/library/releases/**, crates/core/src/library/tests/memory_library.rs, crates/core/src/library/tests/release_listing.rs, crates/core/src/library/tests/release_writing.rs]
reviewed: 2026-11-22
---
# Extending the versions port

Reading order, using releases in core code, adding to the port, and what must not change.

## Reading order
1. `crates/core/src/library/releases.rs`: `Release`.
2. `releases/store.rs`: `ReleaseStore`; each operation's doc comment is its contract.
3. `releases/listing.rs`: `Releases` and `open_version`, the logic on top of the port.
4. `releases/writer.rs`: `ReleaseWriter`, `NewRelease`, `ReleaseError`.
5. `tests/memory_library.rs`, the double, then `tests/release_listing.rs` and `tests/release_writing.rs`; each test opens with the break it catches.

## Using releases in core code
- A function that flattens a template, builds a lineage or plans over flattened entries takes a `Library` (`handle.rs`), the `&dyn LibraryStore` and `&dyn ReleaseStore` together, where it took the store. An entry point makes it with `Library::of(&adapter)`; an overlay keeps the releases with `library.over(&overlay)`.
- A new flattening path takes its `Library` from its caller and reads `library.releases`; a function that only reads content keeps `&dyn LibraryStore`.
- Name the template by a `TemplateReference` (`parse` or `at`), which checked the name; `Releases::read` and `open_version` take nothing else.
- A list, the latest or one version: `Releases::read`. Never use `list_releases` as it comes: its order means nothing.
- Content at a version: `open_version`. Content at a commit: `store.open_commit`, whose `commit` field is the full id to record. Refuse `None` where it is met, naming the template with its version or commit.
- A holder of a `Release` needing its content makes `open_release` public; it does not list again.
- In a test: `Library::of(&store)` with a `MemoryStore` (no releases) or a `MemoryLibrary`; `MemoryLibrary::new(content).with_release("coding", "2.0", 100)`.

## Adding an operation to the port
1. The trait method, a read on `ReleaseStore`, a write on `ReleaseWriter`. Its doc comment is the contract: answers, `None`, each refusal, all-or-nothing for a write; in domain types, never tags.
2. What every adapter would repeat (an order, a lookup, a comparison) goes on top of the port in `listing.rs`, not into the contract.
3. The double: the same contract in `MemoryLibrary`, a write checking everything before it changes anything, with a `with_…` builder for each state a test sets up.
4. A test through the double: of the logic on top, and for a write that each refusal leaves `history()` equal (`a_refused_release_changes_nothing`).
5. Its row in `README.md` or `writes.md`, and a new builder's in `double.md`.

The adapter follows in an item of its own: no item writes two crates.

## Adding a refusal to a write
A variant of `ReleaseError` with one sentence (what is refused, which release, what to do, that nothing was written); the double refusing it before any change, or `with_failing_write` where only a real store can know; a case in `a_refused_release_changes_nothing`; its row in `writes.md`.

## What must not change
- The port orders nothing and resolves nothing: the order and the latest are `Releases`, a version's commit is `open_version`.
- `open_commit` follows no name that can move, a release's tag included (ADR-005).
- No fallback: a version that is not listed is `None`, a listed one whose commit is missing is an error. Neither reads the library as it is now.
- `find` compares versions as written.
- A version a template has is never stored again, and a failed write leaves nothing.
- `WriteError` gets no variant for a release (`writes.md`).
- The port's traits get no default method bodies: an adapter that cannot answer must not compile.
- The double keeps the contract and nothing more.
- The version model stays pure (`../extending.md`).
