---
id:
title: Handlers have no error for content they cannot parse
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/core/src/handler.rs, crates/core/src/toml/**, wiki/pages/core/formats/**]
found_by: [TSK-004 worker, TSK-005 reviewer]
approved_by:
---
## Goal
`HandlerError` has only `UnsupportedStrategy` and `WarningKind` has no "could not read" kind. A TOML target (or
fragment) that is not valid TOML is therefore left unchanged and reported as `SkippedExisting`, which names the wrong
reason. The user should be told that the file or fragment is invalid, and which one. Markdown and later handlers
will meet the same need.

Also (TSK-005 review): Markdown with non-UTF-8 content appends the fragment unread, even under
`markdown-replace`, so a replace silently becomes an append. Refuse or warn instead.
