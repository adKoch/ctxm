---
covers: [scripts/test.sh, scripts/lib/script-tests.sh, scripts/lib/web.sh, docs/scripts.md]
reviewed: 2026-11-30
---
# The refusals of a focused form

Which of the full run's refusals a form of `scripts/test.sh` keeps whole and which it narrows, and how the next form
decides; the forms themselves are in `focused-tests.md`.

The full run refuses before any test, or fails after them, for three reasons. A form starts one part of the run, so
each refusal is sorted by what it guards.

| The full run's refusal | It guards | In a form |
|---|---|---|
| the built web UI is missing or empty (`require_built_web_ui_if_any`) | what the tool needs: the server crate embeds the web UI, and the end-to-end crate builds the binary that holds the server | whole: the crate form asks for it whatever the crate, for it keeps no list of the crates that read it |
| a named test file is missing, or a `*.test.mjs` is not named (`require_tests_as_named`) | the whole set: no test of the scripts drops out unnoticed | narrowed to the name given: the script form asks that its one name is in the list and its file is there (`require_named_test`); the other files stay the full run's question |
| a test file held no test (`require_tests_in_each_file`) | the result: a run of nothing is no pass | whole: it comes with the part's runner, `test_scripts` |

## Deciding for the next form
- A refusal about what the started tool needs is kept whole.
- A refusal about the whole set is narrowed to what the form names, never dropped: the name is checked where the set
  was.
- A refusal inside the part's runner comes with it: a form calls the runner where the part has one (`test_scripts`),
  not the tool beside it.
- In doubt, keep it whole. The price is known: in a fresh worktree the crate form refuses a crate that never reads
  the web UI until `scripts/build.sh` has run (`docs/scripts.md`, Focused test runs).
