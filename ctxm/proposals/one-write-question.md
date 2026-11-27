# one-write-question
Proposed by: foundation-worker, task `REQ-010-3H-template-release` (submission, 2026-11-27).

Proposed: one question for every write command (`commands/apply/question.rs` taking the question's words and a diff source), because `template release`'s `question.rs` repeats its answer parsing and loop.

Also (inspector, 3H r1): one `Confirmation` too, for apply, update, unapply and template release, generic over the plan and the diff source.
