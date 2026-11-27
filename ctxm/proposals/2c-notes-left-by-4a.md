# 2c-notes-left-by-4a
Proposed by: foundation-worker, task `REQ-010-4A-version-pins`. Placed: core parts in 4J, e2e and fixture parts in 4M (decisions-0.8.md, 4A point 7).

7. 2C's notes for 4A not done, apart from nit (i): `unapply/remaining.rs` keeping `[defaults]`; the hostile-`[defaults]` binary tests; the two "locked by 0.7" fixtures; the `OwnPartUnrendered` advice; the 0.6-identifier claims; the advised-update docs; "not up to date once" via `update --all` and the API; `plan_files` at 27 lines; `draft_sandbox` runners; the test nits.

Docs: wrong `architecture/glossary/library-terms.md` — `pin` is still "(source, commit) … a commit id only, never a version"; it is now a version with its commit, or a commit (terms: version pin, commit pin).
Docs: wrong `core/library/storage-and-pins.md` — "A pin is `(source, commit)`".
Docs: wrong `core/library/versions/port/reading.md` — "Per-template pins (planned) record that commit beside the version" is built now; it should point to `core/history/version-pins/`.
Docs: wrong `cli/unapply-command/taking-out.md` — the flow doesn't mention the version-pin check before planning (`UnapplyError::Pin`).
Docs: missing `testing/probes/history/history-lock-probes.md` — hostile pin cases (branch, tag, `HEAD~1`, short, version grammar) and the moved or deleted release probe.
Docs: missing the new test helpers (`history/tests/pin_support.rs`, `tests/e2e/src/lock_pins.rs`) in the testing helper-tools pages.

Proposed: one commit-id check — `is_commit_id` (core, `history/pin.rs`) is repeated by the git adapter (`library-git/src/pin.rs`, `looks_like_id`) and the `MemoryLibrary` double; both should use the core's. Outside my scope (library-git crate, `library/tests`).
Proposed: the 2C notes in finding 7 go to an item that owns `unapply/**`, `update/whole.rs` and `tests/e2e`.

"Proposed: the 2C notes in finding 7 go to an item that owns `unapply/**`, `update/whole.rs` and `tests/e2e`."

The 2C notes themselves are in `ctxm/plans/v0.8.md` (grep "Notes from 2C").
