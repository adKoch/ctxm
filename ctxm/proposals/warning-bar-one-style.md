# One warning-bar style for `.withheld` and FragmentScreen marks
Proposed by problem-solver, task `REQ-010-5V-plan-clashes-screens` (fix round 1): "decide whether `.withheld` in `web/src/app.css` and the `.mark, .withheld` block in `web/src/views/FragmentScreen.svelte` should use `WarningNote` or a shared class. Why: they draw the same warning bar, one on the page and one on `--color-surface`, the same copying pattern as nit 2, but outside this item's three copies."

Added by inspector, task `REQ-010-5V-plan-clashes-screens` (round 2), nits for the same web item: `web/src/lib/draft/words.ts:1-4`
header says two things about a pin; `web/tests/ui-contrast.test.ts:44` and `look/README.md:39` long lines; one
"find a note by role and words" helper in `web/tests/helpers.ts` for `clash-warning.test.ts:25-27`,
`draft.test.ts:26-30` and `:84`; `checks/ui-testing.md:12-13` bullet wording.
