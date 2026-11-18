# TSK-152 status

- In-scope work committed on task/TSK-152-lock-format-5 (lock format 5, `ManagedFile.templates`).
- Blocked: 6 files outside scope need a one-line mechanical change each; without them the workspace does
  not build. The edits are in `tsk-152-out-of-scope.patch` (`git apply` it). With them, scripts/check.sh passed.
- Next: once the scope is extended, apply the patch, run scripts/check.sh, amend/commit, submit.
