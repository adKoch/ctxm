# replacement-remove-only-own-staged

Proposed by: inspector, task v0.8-cli-followups (inspection r1).

Proposed: have `replacement::replace` remove the staged file only when this run created it, because a failed `create_new` on an existing `<file>.<pid>.new` (a left-over, or a planted file or link) now deletes something the run did not write (`crates/cli/src/replacement.rs:13-16`; shared with the registry, outside this item).
