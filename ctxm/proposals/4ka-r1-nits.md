# 4Ka inspection r1 nits

Proposed by: inspector, task REQ-010-4Ka-release-store-core (inspection r1). Thirteen nits, nothing blocking; quoted verbatim.

## Findings

1. **(nit) `crates/library-git/src/write/release/tests.rs:54-60`: the expected value is now built by the constructor under test.**
   - Before, a literal pinned `template: "rust"`, `version 1.0` and the cause against what `taken_back` built.
   - Now both sides come from `ReleaseError::stopped`, so a wrong template or version inside `stopped` passes.
   - No other saved test pins them: `crates/core/src/library/tests/release_writing.rs:102-121` asserts the tag, the file and the cause words, never "the release `coding@3.0` stopped".
   - Private fields force the change; one message assertion would give the check back.

2. **(nit) `crates/core/src/library/releases/unfinished.rs:52-57`: `first_cause` drops what the earlier unfinished release left.**
   - If the first stop left the file and the second only a tag, the file is no longer named.
   - `release_writing.rs:152-168` uses the same `left` both times, so it cannot see this. No caller passes an unfinished cause today.

3. **(nit) `crates/core/tests/contract/release_store/reads.rs:45-58`: `coding-extra` and `Coding` are never compared with an expected value.**
   - They are only compared at-once against alone. A side that lists nothing for either, or drops capitalised names, passes on both sides.
   - Only `coding` and `nix` have absolute values (`:32-40`).

4. **(nit) `crates/library-git/src/tests/release_store_contract.rs:22-29, 78-84`: the adapter's `Kept` leaves out the object store.**
   - It holds references, status and the template's file. `ContractSide::Kept` is documented as "Everything a write could change" (`mod.rs:27`).
   - A refused release that leaves a blob, commit or tag object behind passes "nothing changes". This is T-3 observation 3's subject.

5. **(nit) `crates/core/src/library/releases/listed_once.rs:29-32`: no saved test sends an error through `ListedOnce`.**
   - Neither a store-level failure nor one template's own error is tested through `library_warnings`; `one_listing.rs` covers the Ok path only.
   - "The same errors at the same template" (`port/listing-all.md:20`) rests on the worker's unsaved probe.

6. **(nit) `crates/library-git/src/releases/listing.rs:44-45`: the changed error reaches further than the report says.**
   - The report says the status names the listing failure before a damaged tag. `list_releases` goes through the same reading (`releases.rs:41-44`).
   - So every caller of a single template's listing gets the new words in that state, not only the status. No fixture has the state.

7. **(nit) `crates/library-git/src/releases/listing.rs:79-83, 90-93, 101-106`: a template and its version travel as a tuple read by `.0`.**
   - `named.0` and `&(String, Version)` break clean-code rule 14; a small type would name them.

8. **(nit) `crates/core/src/library/flatten/at.rs:23-30`: `Deref` on a plain data struct.**
   - It exists so the CLI compiles untouched (main's decision). It hides that `flatten_at` answers two things; see `flatten_at.rs:43`, `*flattened`.
   - It should go when the CLI's callers are next touched.

9. **(nit) `crates/core/src/words/clash.rs:10-18, 24-32`: a second way beside the file's own pattern.**
   - Words are read by array index here; `words.rs:67-76, 164-166` uses `CodeRisk::ALL` and `name()`.
   - A new variant can be given an existing index, and only the test catches it.
   - `words/clash/tests.rs` has no `//!` header and writes `catches:` as `///`.

10. **(nit) `tests/e2e/src/lock_pins.rs:67-130` repeats `crates/library-git/src/tests/objects.rs:23-62`.**
    - Both hash candidates until four digits are shared (clean-code rule 15).
    - `lock_pins.rs` now has two reasons to change, version-pin lock texts and hostile object ids (rule 12).

11. **(nit) `tests/e2e/tests/cli_pin_object_ids.rs:75-87`: a rare spurious failure is possible.**
    - The four-digit helpers assume no other commit of the fixture shares the head's digits.
    - Head ids vary with the clock, so the run fails as ambiguous about once in 65536 per other commit.

12. **(nit) `crates/library-git/src/library.rs:76-79`: an unreadable object is told as "has no commit".**
    - With the shared rule, `open_at` reaches `only_commit_starting`. A header that cannot be read there becomes `UnknownCommit`.
    - `pin.rs:61-62` says a failed read is "never an answer". The refusal still holds and nothing is written.
    - This is the existing mapping (proposal `open-error-unreadable-pin`), now with a second way in.

13. **(nit) `wiki/pages/core/library/versions/port/extending/port-changes.md:14` and `:20`: two helpers for a refused write, no rule which.**
    - Line 14 names `refused_leaving_all`, line 20 `refused_leaving_history`.

Not reported, per the 23:11 rulings: the pin refusals name the id only (4Kd), and the tag-object lock pin in `update` and `status`.

