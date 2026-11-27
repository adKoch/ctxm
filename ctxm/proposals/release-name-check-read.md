# release-name-check-read
Proposed by: foundation-worker, task `REQ-010-3E-release-plan` (submission, 2026-11-27).

Proposed: a read operation on the versions port that says whether the store can hold a release name, so `--dry-run` shows `UnusableName` instead of only the write, because the owner sees the refusal only after answering yes.
