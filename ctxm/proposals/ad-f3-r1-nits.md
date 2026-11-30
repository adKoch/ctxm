# AD-F3 r1 nits and proposals
Proposed by: inspector, task `AD-REQ-009-F3-test-support-folder` r1 (0 blocking).

Main: the files outside the scope letter are accepted (each follows from the move). `library-skip-test-and-lint-e2e.md` now points at the wrong README after the merge.
- Move the metrics-only `SUPPORT` and `FIXTURES` out of `tests/support/testing.sh` into a metrics-side file, under names that say "metrics".
- Move the "test files are named in `scripts/lib/test-files.sh`" paragraph from `tests/metrics/support/README.md:16-19` to `tests/support/README.md`, and name `TEST_SUPPORT` there.
- `tests/support/testing.sh:17` (136 columns) and `tests/metrics/support/README.md:29` (128 columns) past the 120 wrap.
- The worker reported 12 test files' source lines updated; the inspector found 7 sourcing `testing.sh` directly.
