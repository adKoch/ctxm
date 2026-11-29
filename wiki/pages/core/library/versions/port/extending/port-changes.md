---
covers: [crates/core/src/library/releases/**, crates/core/src/library/tests/memory_library.rs, crates/core/src/library/tests/release_listing.rs, crates/core/src/library/tests/release_writing.rs, crates/core/tests/contract/release_store/**]
reviewed: 2026-11-29
---
# Changing the versions port

How to add an operation or a refusal to the versions port, keeping what `README.md` says must not change.

## Adding an operation to the port
Two worked examples: `store_release`, a new trait (`ReleaseWriter`), and `list_all_releases`, a method added to
`ReleaseStore`.
1. The trait method, a read on `ReleaseStore`, a write on `ReleaseWriter`. Its doc comment is the contract: what it
   answers or stores, what `None` or an empty list means, each refusal, and for a write that it is all or nothing. It
   speaks in domain types (`Version`, `Release`, a commit id), never of tags.
2. What every adapter would repeat (an order, a lookup, a comparison) goes on top of the port in `listing.rs`, not into
   the contract.
3. The double: the same contract in `MemoryLibrary`, a write checking everything before it changes anything, with a
   `with_…` builder for each state a test sets up. A builder no test uses is not added.
4. What the operation itself answers: a contract case both sides run (`contract-cases.md`), a refused write through
   `refused_leaving_all`. Logic on top is tested through the double alone.
5. Its row in `../reading.md` or `../writes.md`, and a new builder's in `../double.md`.

A new trait can come before its adapter, in an item of its own. A method added to a trait an adapter implements changes
the core, every double and every adapter in one item: it has no default body, so nothing compiles until each answers.
`list_all_releases` did: the trait method, `AllReleases`, the double, `GitLibrary` (`releases/listing.rs`) and one
contract case.

## Adding a refusal to a write
A variant of `ReleaseError` with one sentence (what is refused, which release, what to do, that nothing was written);
the double refusing it before any change, or `with_failing_write` where only a real store can know; a test sending it
through `refused_leaving_history` (the core's, on the double alone) or, as a contract case both sides run,
`refused_leaving_all` (`contract-cases.md`); its row in `../write-refusals.md`.

**Worked example:** `UnusableName`, which only a store can know: the variant, its `NameRefusal` reason and their
sentences in `writer.rs`, the double's `with_unusable_name` refusing before any change (`memory_library/storing.rs`),
the test `a_name_the_library_cannot_use_in_a_release_is_refused_naming_the_template_and_why` in `release_plan_writes.rs`
through `refused_leaving_history`, and its row in `../write-refusals.md`.
