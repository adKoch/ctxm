---
id:
title: "docs/cli.md still says a project with another template is refused by ctxm apply"
status: proposed
requirement: REQ-009
release:
milestone:
branch:
depends_on: []
scope: [docs/cli.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-154 reviewer
approved_by:
---
## Goal
Since TSK-154, `ctxm apply <template>` on a project with another template adds it (review with `templates a, b, all
at commit ...`, `CONFLICT` marks, exit 2 when conflicts are left). `docs/cli.md` §`ctxm apply` still says "a project
with another template applied is refused (one template per project in 0.1)" and does not describe the added review
or exit code 2. `docs/cli.md` was outside TSK-154's scope; if TSK-156 (release note "with TSK-156") already covers it,
join this item to it.

## Acceptance criteria
```gherkin
Scenario: the user doc matches apply
  Given docs/cli.md's ctxm apply section
  When a reader looks up applying a second template
  Then it says the template is added, how the review shows it, and that conflicts exit 2
```
