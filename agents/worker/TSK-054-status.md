# TSK-054 status (worker)

- 2026-10-31: implementation, tests, docs and wiki committed on `task/TSK-054-screen-addresses`.
- Blocked: the screen addresses live in `window.history`, which happy-dom keeps for a whole test file, so
  `web/tests/browse.test.ts` and `projects.test.ts` (9 tests) open on the address the previous test left. The fix is
  in `web/tests/helpers.ts` (outside the scope): `mountApp` starts at `/` with no entry, and a new `reloadApp` mounts
  in the same tab (the navigation tests use it). The diff: `agents/worker/TSK-054-helpers.patch`. With it applied,
  build, lint, test (102 web tests) and check-wiki all pass.
- Next, once the scope includes `web/tests/helpers.ts`: `git apply agents/worker/TSK-054-helpers.patch`, run the
  minimal tier, delete these two notes, commit, submit.
