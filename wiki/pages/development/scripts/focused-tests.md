---
covers: [scripts/test.sh, scripts/lib/script-tests.sh, scripts/lib/tests/focused-tests.test.mjs, docs/scripts.md]
reviewed: 2026-11-29
---
# Focused test runs

How `scripts/test.sh` runs one crate or one test binary alone, and how the next form is added; the forms and their
refusals are in `docs/scripts.md` (Focused test runs).

- A focused run or a failing-first proof goes through a form, never through `cargo` or `node` started by hand
  (`.claude/rules/clean-code.md` rule 20). The minimal check stays `scripts/check.sh`.
- A form's word is the first argument. Any other first word, or none, is the full run, and its arguments are cargo's.

## Reading the code
1. `scripts/test.sh`, the header's usage lines, then `main`: the first word picks the form; each form is one function,
   `test_<what>`.
2. `test_everything`: the full run, as it was before the forms.
3. `test_crate`: its usage guard (`refuse_form_use`), the full run's refusal for its part, then the one tool.
4. `scripts/lib/tests/focused-tests.test.mjs`: `runTests` and the recording tools, then per form one test that it
   starts only what it names, and one per refusal.

## Adding a form
1. Pick a word of the script's own that `cargo test` does not have (`--crate`). Add its case to `main`, passing on the
   rest (`"${@:2}"`).
2. Write `test_<what>`, in this order: the usage guard through `refuse_form_use`; every refusal the full run makes for
   that part (the built web UI for Rust); the tool, started as the full run starts it. Reuse the full run's function
   for the part (`test_scripts`, `web_test`), giving it a parameter when it needs one.
3. Add the usage line to the script's header, and the row and each refusal's line to `docs/scripts.md` (Focused test
   runs).
4. Save in `focused-tests.test.mjs`: the form starts only what it names (`runTests`, then compare `started`), and each
   refusal of its own (`refusedWith`). A tool the case must really run is left out of `runTests`'s stand-ins.
5. Probe the real run, and a full `scripts/test.sh`: the same steps and counts as before.

## What must not change
- `scripts/test.sh` without a form's word runs the same steps, in the same order, with the same refusals;
  `scripts/check.sh` calls it so.
- Arguments that are no form go to `cargo test` as they are: `scripts/test.sh -- --nocapture` and
  `scripts/test.sh <name>` are named in other pages.
- A form starts nothing but what it names, and skips no refusal the full run makes for that part.
- A form's own refusal is one `error:` line that ends `; no test was run`, exit 1; a tool's refusal passes through
  with the tool's code.
- A form has no budget of its own and no test-mode branch: it runs within the script's budget.
