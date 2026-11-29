# env-leak-test-diff-path

Proposed by: reviewer, task REQ-010-4Kc-e2e-fixtures (review r1), from its nit and seeded break 3.

- Seeded break 3: in `crates/server/src/api/diff.rs:119` I disabled the diff-line withholding. All 11 `plan_clashes` tests still passed. The `.env` content is not exposed through that path in these replies, so the worker's change is not at fault. The leak test covers the draft-preview reply only.
- Both seeds went into the worktree and were restored from backups. `git status` in the worktree is clean.
- `cli_update_all_unread` uses `--dry-run`, and it compares snapshots of the sandbox and home before and after. They are equal, so nothing is written. It also checks exit 0 and a single note that names the project.

- (nit) The `.env` leak test cannot see a leak through `diff.rs` (seeded break 3 above). The worker did not cause this.
