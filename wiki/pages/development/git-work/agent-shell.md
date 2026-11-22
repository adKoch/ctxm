---
covers: [scripts/lib/budget.sh, scripts/lib/budget-run.sh, scripts/browser/**]
reviewed: 2026-11-22
---
# Agent shell notes

What an agent's tool calls do to scripts and probes: escapes, timeouts, job control, and how a stopped command ends.

- **Escapes in tool input:** an agent's tool input decodes `\uXXXX` escapes, so such a character in a script or a test
  is written by a script and checked with `grep`, not typed.
- **A timeout is not a kill:** a command over its timeout is moved to the background, under a `bash -c` that leads its
  own session, and keeps running. A probe that
  signals a background job needs `set -m` (job control): non-interactive bash starts it with INT ignored.
- **A task stop:** the budget pages (`../script-budgets/limits.md`) say what a script's own stop leaves behind; how the
  harness ends a command on a task stop was not observable in the 0.8 runs.
