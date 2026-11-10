---
id:
title: "CLI: template add with a missing path names the missing path"
status: became TSK-117
requirement: REQ-005
release: 0.5
milestone: 2
branch:
depends_on: [TSK-109]
scope: [crates/cli/src/commands/template/add/**, tests/e2e/tests/cli_template_refusals.rs, wiki/pages/cli/template-command.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - milestone 2 test 0.5 (tester)
approved_by:
---
## Goal
`ctxm template add <name> <missing path>` says "adding a file needs --target and --merge-type", which misleads when
the path does not exist. It should say the path does not exist (exit 1 and nothing written stay as they are).

## Acceptance criteria
```gherkin
Scenario: a missing path is named
  When I run ctxm template add base ./no-such-thing
  Then it exits 1, says that ./no-such-thing does not exist, and the library is unchanged
```
