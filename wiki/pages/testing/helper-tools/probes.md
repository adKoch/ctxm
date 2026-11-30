---
covers: [scripts/probe-*.sh, tests/e2e/src/**, web/stub/**, scripts/browser/lib/**]
reviewed: 2026-11-30
---
# Writing a probe

How a probe is written and run, how it becomes a test, and where a missing tool goes.

## Writing and running a probe
- A probe is a script, a probe crate or an e2e-style test written for one question. Its script and output go in the
  task's folder `ctxm/tmp/<task-name>/` (git ignores it); the shell limits and the probe-crate recipe are in
  `../../development/git-work/worktrees.md`.
- What to try per area: `../probes/README.md`, `../method/probe-matrices.md`, `../method/probing-refusals.md`,
  `../library-probes/`.
- Stop what you started by its PID, never by name (`.claude/rules/ctxm-project.md` rule 4).

## From probe to test
A probe that finds a defect becomes a test in the layer where the defect lives (`../tests-and-tags.md`): a golden
vector for a merge, a unit test for a function, an e2e case for a command or a refusal. The project has no named-break
gate and no tag; the reviewer decides which probe stays. A probe that passes is not saved.

## A missing tool
Add it to `tests/e2e/src/` (shared by every test, never copied or loaded with `#[path]`) or `web/stub/`, in the same
task as the first test that needs it, and list it in `../e2e/README.md`. A fixture built ahead of its tests (the release
fixtures, REQ-010 3T) is the planned exception: its own item says which later item uses it. A browser helper goes into
`scripts/browser/lib/` (`../../web-ui/checks/browser-drivers/extending.md`).

A probe asked again that no test can hold becomes a probe script: copy `scripts/probe-terminal-colour.sh`, write only
into the run's folder, follow `../../development/scripts/probe-tools.md`.
