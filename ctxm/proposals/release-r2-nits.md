# release-r2-nits
Proposed by: inspector, task `REQ-010-3G-git-release` (inspection r2, 2026-11-27; placed by main).

- `releases/unfinished.rs:12-26`: `Unfinished`'s "at least one of `tag` and `file` is set" is not kept by a constructor (fields are `pub`); a `cause` that is itself `Unfinished` reads "the library refused it".
- `write/manifest_change.rs:99-101` and its test: the unchanged-text guard repeats the entry and file checks, and its test does not catch the guard's removal; keep one.
- `extending-releases.md`: name `releases::release_named` as the one rule.
