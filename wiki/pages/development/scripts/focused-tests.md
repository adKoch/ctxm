---
covers: [scripts/test.sh, scripts/lib/script-tests.sh, scripts/lib/tests/focused-tests.test.mjs, docs/scripts.md]
reviewed: 2026-11-30
---
# Focused test runs

How `scripts/test.sh` runs one crate, one test binary or one script test file alone, and how the next form is added;
the forms and their refusals are in `docs/scripts.md` (Focused test runs).

- A focused run or a failing-first proof goes through a form, never through `cargo` or `node` started by hand
  (`.claude/rules/clean-code.md` rule 20). The minimal check stays `scripts/check.sh`.
- A form's word is the first argument. Any other first word, or none, is the full run, and its arguments are cargo's.

## Reading the code
1. `scripts/test.sh`: the header's usage lines, then `main`. The first word picks the form: a form is a function its
   `case` names (`test_crate`, `test_script_file`). `test_scripts` and `web_test` are no forms, whatever their names:
   each runs a part, for the full run and for a form alike.
2. `test_everything`: the full run, as it was before the forms.
3. `test_crate`: its usage guard (`refuse_form_use`), the full run's refusal for its part, then the one tool.
4. `test_script_file`: the same shape. `require_named_test` (`scripts/lib/script-tests.sh`) checks its name, and it
   runs through `test_scripts`, as the full run does.
5. `scripts/lib/tests/focused-tests.test.mjs`: `runTests` and the recording tools, then per form one test that it
   starts only what it names, and one per refusal.

## Adding a form
The script form came after the crate form and is the example to copy.
1. Pick a word of the script's own that `cargo test` does not have. Add its case to `main`, passing on the rest
   (`"${@:2}"`).
2. Write `test_<what the form names>`, in this order: the usage guard through `refuse_form_use`; the full run's refusals
   for what the form starts, each whole or narrowed to what the form names (`form-refusals.md`); the tool, started as
   the full run starts it. Reuse the full run's function for the part, giving it a parameter when it needs one:
   `test_scripts` got its list of files so, and `web_test` (`scripts/lib/web.sh`) would for the web UI's tests.
3. A name from the command line that picks a file is compared, whole, with a list the project keeps
   (`require_named_test`) before any tool reads it, for Node takes its arguments as patterns. Print it quoted
   (`printf '%q'`).
4. Add the usage line to the script's header, and the row and each refusal's line to `docs/scripts.md` (Focused test
   runs) and `when-to-run.md`.
5. Save in `focused-tests.test.mjs`: the form starts only what it names (`runTests`, then compare `started`), and each
   refusal of its own (`refusedWith`). A tool the case must really run is left out of `runTests`'s stand-ins. They
   catch a tool started by name; Vitest is started by its path (`web_tool`), so a web form needs a stand-in there.
6. Probe the real run, and a full `scripts/test.sh`: the same steps and counts as before.

## What must not change
- `scripts/test.sh` without a form's word runs the same steps, in the same order, with the same refusals;
  `scripts/check.sh` calls it so.
- Arguments that are no form go to `cargo test` as they are (`scripts/test.sh -- --nocapture`,
  `scripts/test.sh <name>`).
- A form starts nothing but what it names, and skips no refusal the full run makes for what it starts
  (`form-refusals.md`).
- A script test file runs only by its name in `scripts/lib/script-tests.sh`; no form takes a path or a pattern.
- A form's own refusal is one `error:` line ending `; no test was run`, exit 1; a tool's refusal passes through with
  the tool's code.
- A form has no budget of its own and no test-mode branch.
