# Proposal: one import path for kept_unmanaged
From: inspector, task REQ-009-1E-kept-unmanaged-once round 1 (2026-11-20).

Proposed: point `crates/cli/src/commands/draft/printed.rs` and `crates/cli/src/commands/apply/drafted/reviewed.rs` at `crate::porcelain::{kept_unmanaged, KEPT_UNMANAGED}` and delete the re-export in `commands/status.rs`. That leaves one import path and `status.rs` no longer carries names `ctxm status` does not use. Both files were outside 1E's scope, and it changes no behaviour.

Related nits from the same inspection (not blocking, merged as is):
- `porcelain/draft.rs` and `porcelain.rs` headers do not say the module now also holds the human wording used by `unapply --template` (finding 2).
- `taking_out/review.rs:92` passes a bare `false` instead of reading the plan's history, as the draft's apply review does (finding 3).
- Docs: `wiki/pages/cli/apply-command/draft.md` line 29 and `cli/output-and-exit-codes/porcelain.md` (also the worker's three Docs lines) for librarian W1.
