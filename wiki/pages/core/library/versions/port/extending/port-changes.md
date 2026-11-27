---
covers: [crates/core/src/library/releases/**, crates/core/src/library/tests/memory_library.rs, crates/core/src/library/tests/release_listing.rs, crates/core/src/library/tests/release_writing.rs]
reviewed: 2026-11-27
---
# Changing the versions port

How to add an operation or a refusal to the versions port, keeping what `README.md` says must not change.

## Adding an operation to the port
The write side is the worked example: `store_release` came in a commit of its own.
1. The trait method, a read on `ReleaseStore`, a write on `ReleaseWriter`. Its doc comment is the contract: what it answers or stores, what `None` or an empty list means, each refusal, and for a write that it is all or nothing. It speaks in domain types (`Version`, `Release`, a commit id), never of tags.
2. What every adapter would repeat (an order, a lookup, a comparison) goes on top of the port in `listing.rs`, not into the contract.
3. The double: the same contract in `MemoryLibrary`, a write checking everything before it changes anything, with a `with_…` builder for each state a test sets up. A builder no test uses is not added.
4. A test through the double: of the logic on top, and for a write that each refusal leaves `history()` equal (`a_refused_release_changes_nothing`).
5. Its row in `../reading.md` or `../writes.md`, and a new builder's in `../double.md`.

The adapter follows in an item of its own: no item writes two crates.

## Adding a refusal to a write
A variant of `ReleaseError` with one sentence (what is refused, which release, what to do, that nothing was written); the double refusing it before any change, or `with_failing_write` where only a real store can know; a test sending it through `refused_leaving_history`; its row in `../write-refusals.md`.

**Worked example:** `UnusableName`, which only a store can know: the variant, its `NameRefusal` reason and their sentences in `writer.rs`, the double's `with_unusable_name` refusing before any change (`memory_library/storing.rs`), the test `a_name_the_library_cannot_use_in_a_release_is_refused_naming_the_template_and_why` in `release_plan_writes.rs` through `refused_leaving_history`, and its row in `../write-refusals.md`.
