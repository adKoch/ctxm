# Tests find the note by its words; drop WarningNote hook
Proposed by: inspector, task `REQ-010-7G-web-stub-warning-bar` r1.

Move the tests that find the note by class (`web/tests/browse.test.ts:115-116,126`, `projects.test.ts:103,135`, `draft.test.ts:103`, `resolve.test.ts:139`) onto `noteSaying`, then drop `hook` from `WarningNote` — the class exists only for them now, and those files are outside 7G's named tests.
