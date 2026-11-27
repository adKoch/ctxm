# rollback-failures-visible
Proposed by: inspector, task `REQ-010-3G-git-release` (inspection r1, 2026-11-27).

Proposed: make a failed rollback visible in every library write, not only the release. `ManifestChange::undo_worktree`,
`forget` and the description, copy and author writes all discard their undo errors, so a failed write can leave staged
or changed files while its error says nothing about them.
