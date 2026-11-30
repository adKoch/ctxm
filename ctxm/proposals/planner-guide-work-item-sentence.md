# The guide's work-item sentence reads hard; "fix item" has no source in agents-base
Proposed by: inspector, task `AD-REQ-010-A1-planner-sizing-text` (round 3, nit 1; A1 merged at the round limit).

`ctxm/agents-base/ctxm/planner-guide.md:16-18`, the sentence the fix rewrote: "the lines that take a worker slot, a
worker's or a fix item's for `problem-solver`; inspector, reviewer, tester, main and planner lines are not work items."
- It closes round-2 nit 1 in substance: the worker slot is now the test, and main and planner lines are excluded by
  name.
- "a worker's or a fix item's for `problem-solver`" is hard to parse on first reading; the possessives hang without
  their noun.
- "fix item" is defined only in `ctxm/release-planning/CLAUDE.md:9` and `:21`. In a project on agents-base alone the
  guide uses the term without a source, nine lines above "Never plan `problem-solver` up front" (`planner-guide.md:26`),
  so a planner there can wonder when such a line would be in a plan at all.

Also raised by the reviewer, task `AD-REQ-010-A5-update-context-manager` (A6, nit): the counting sentence names "a fix
item's for `problem-solver`" as a work item while "Choosing the role" says never to plan `problem-solver` up front;
they agree (fix items come from replans), but the wording could confuse a reader.
