---
covers: [crates/cli/src/commands/apply/**, crates/core/src/apply/**, crates/core/src/update/**, crates/core/src/unapply/**]
reviewed: 2026-11-20
---
# Plans, dry runs and questions

Where the plan, its identifier, the question, a stale plan and the risky marks are described for `apply`, `update` and
`unapply`; the rules are `.claude/rules/cli.md` (7 to 10).

| Topic | Answer | Page |
|---|---|---|
| The plan: per-file lines (path, merge type, change, marks, warnings), the count of changes that can run code | a core value (`ApplyPlan`, `UpdatePlan`, unapply's plan); the CLI prints it in text and as `plan`, `change`, `mark`, `warning`, `conflict`, `kept` records | `../../core/history/plans/README.md`, `../output-and-exit-codes/porcelain.md` |
| The identifier | hex SHA-256 over a version tag, the request, every fragment, every target's bytes before and the write plan; a tag bump refuses old identifiers | `../../core/history/plans/apply/identifier.md` |
| `--dry-run`, `--yes <id>` | the dry run prints the plan and its identifier and writes nothing; `--yes` is compared with the plan's identifier before anything is printed, and a mismatch is exit 1 | `README.md` (flow, steps 3 and 5) |
| The question | `Apply? [y/N/d=show diff]` on stderr; `y` or `yes` writes, `d` shows the diff, any other answer or end of input aborts with exit 3 | `review.md` |
| A stale plan | after a `y` the plan is made again; a different identifier (a file edited, the library moved) is exit 1 and nothing is written; the server's equivalents are `409 plan-changed` and `library-changed` | `README.md` (step 6), `../../server/local-security/writes.md` |
| Risky changes | `CodeRisk` marks a created or modified file that is executable, `.envrc`, `.mcp.json`, Claude settings, a `#!` script or under `.git`; shown as `!! CAN RUN CODE` and counted | `../../core/history/plans/apply/README.md`, `../../security/README.md` |
| Exit codes of a refused or declined plan | 1 error or stale, 2 conflicts left, 3 declined | `../output-and-exit-codes/README.md` |
