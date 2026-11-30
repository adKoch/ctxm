# 7J r2 nits
Proposed by: inspector, task `REQ-010-7J-e2e-layout-paths` r2 (0 blocking).

- `wiki/pages/testing/e2e/fixtures-with-releases.md:35-36`: "never raised" is too wide; the caught panic stays stored and the next failing git2 call on that thread raises it (`clock_guard.rs:5-6` words it right)
- `tests/e2e/tests/join_by_copy.rs:139-144`: the assertion is now stricter than on main (only paths under the templates or fragments folders)
- `tests/e2e/src/object_ids/clock_guard.rs:12-13, 72-73`: "objects all read" promises more than a header read
- `tests/e2e/src/library_repo.rs:13`: `mod layout;` after the `use` lines
