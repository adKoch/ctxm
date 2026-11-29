# Shared stand-in-on-PATH test helper
Proposed by: inspector, task `REQ-012-7L-test-entry` r1.

Move the stand-in-on-`PATH` helper into `scripts/lib/tests/scratch.mjs` and have `script-tests.test.mjs` use the recording form, because two test files now carry near copies and each further form's tests would be a third reader.
