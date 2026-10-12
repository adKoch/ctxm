# TSK-042 status (remove before submitting)

Waiting on a scope extension (Exception input-required). Done and committed: the Markdown restore
(`crates/core/src/markdown/restore/`), `unapply/restore.rs`, the three-way flag rule, unit tests, wiki pages.

Left once the scope allows it:
1. `crates/core/tests/vectors/operations.rs`: operation `restore-markdown` (inputs `base`, `ours`, `theirs`) calling
   `MarkdownHandler.restore`, mapped like `three_way_merge`. Then copy the eight checked cases from
   `agents/worker/tmp-task/vectors/` (if the worktree survived) to `tests/vectors/markdown/unapply-*`; otherwise
   regenerate them (names and shapes in `wiki/pages/core/formats/markdown/restore.md` and the Exception).
   Update `wiki/pages/development/golden-vectors.md` (operation list).
2. Rename `Release::Restore { original_flag }` in `history/save.rs` (to `exact_flag`) and its uses in
   `update/released.rs` and `history/tests/update_save.rs`, plus `unapply/file.rs` and `original-flag.md`.
3. Minimal tier, then the Submission.
