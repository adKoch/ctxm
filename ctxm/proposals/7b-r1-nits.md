# 7B r1 nits, Docs lines and proposals
Proposed by: inspector, task `REQ-010-7B-core-library-nits` r1. (0 blocking).

Full report `ctxm/tmp/REQ-010-7B-core-library-nits/inspection-r1.md` (deleted with the group). Main: the 5 Docs lines go to the librarian's maintenance batch after milestone 1.
- nit 1: the other-template stale plan is checked only at e2e now (`library_release.rs:73-94`); proposal: a `ContractSide` builder for a second held template
- nit 2: `crates/server/tests/contract/versions.rs:117-118` edited outside scope (forced by the Deref removal)
- nit 3: `first_cause_and_all_left` returns a tuple; later stop's tag/file win, unstated
- nit 4: `warning.rs:95-98` `Store` arm untested, may double-escape already escaped names; proposal: a saved test building `LibraryWarning::Unreadable` with a multi-line `Store` text
- nit 5: `flattened.flattened.…` in `flatten_at.rs`, `versions.rs`
- nit 6: `update/tests/listed_once.rs:2` header names `ListedOnce` (see `listed-once-doc-mentions`)
- Docs: write-refusals.md:30, :18; writes.md:45-48; listing-all.md:24, :32; port/README.md:19; extending/README.md:20
