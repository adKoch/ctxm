# A new server route that sends file content needs a withheld test

Learned in TSK-162 review (2026-11-19).

- Every server answer that carries project file content or diff lines (`getLocalDiff`, `getIncoming`, and since
  TSK-162 `getDraftPreview`) withholds a denylisted path with `crate::denylist::is_denied`.
- `crates/server/tests/contract/withheld.rs` holds one contract test per such route on the `secrets_applied`
  fixture (`.env` listed, `withheld: true`, no content or lines). A new content-sending route without a test there
  (or a unit test of its withheld branch) leaves the secret rule unguarded against regression.
- Check also: `docs/api/README.md` Denylist table has a row for the route; `wiki/pages/server/local-security.md`
  ("Only managed files") still matches the README's Security section.
