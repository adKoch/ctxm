# 7C r2 nits
Proposed by: inspector, task `REQ-010-7C-git-store-test-nits` r2 (0 blocking).

- `crates/library-git/src/tests/all_releases.rs:50-52, 69, 74`: the reason for opening the library twice sits on the fixture, not at the test
- `all_releases.rs:1-3`: the file header no longer covers the file
- Docs: `wiki/pages/core/library/versions/port/git-adapter.md` says nothing of a listing when `packed-refs` cannot be read (see `packed-refs-reported-once`)
- Docs: the 4Ka report's account of the changed listing error is missing (only nit 6's line in `4ka-r1-nits.md`)
