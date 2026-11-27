# status-cli-r2-nits
Proposed by: inspector, task `REQ-010-3I-library-status-cli` (inspection r2, 2026-11-27; placed by main).

- `error.rs:121-125` `escaped_cut` only renames `Names::Escaped.cut`; its one caller can call it directly.
- `error/entry_problem.rs:39-40` a missing blank line.
