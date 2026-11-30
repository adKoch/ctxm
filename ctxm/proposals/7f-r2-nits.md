# 7F r2 nits
Proposed by: inspector, task `REQ-010-7F-server-query-nits` r2 (0 blocking).

- `crates/server/src/api/request/classified.rs:53-56`: only map-shaped reads pass through; a future non-struct `Params<T>` would be refused as unreadable; the module comment does not say `T` must be a struct
- `classified.rs:60, 66`: `Told` and `told`, one word for two things
- `crates/server/tests/contract/query_required.rs:58-62`: can pass having checked nothing (assert at least one operation was exercised)
- `wiki/pages/server/local-security/guard.md:36`: ragged line
