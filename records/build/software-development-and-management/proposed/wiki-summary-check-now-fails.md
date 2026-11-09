---
id:
title: "Wiki texts still call the summary check a warning"
status: done   # librarian 2026-11-09
requirement: REQ-004
release: 0.5
milestone:
branch:
depends_on: [TSK-111]
scope: [wiki/guidelines.md, wiki/pages/development/scripts.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-111 worker
approved_by:
---
## Goal
Since TSK-111 `scripts/check-wiki.sh` fails on a page with no one-sentence summary and prints no `warning:` lines.
Two texts outside TSK-111's scope still describe the old behaviour:
- `wiki/guidelines.md` § Checks: "It also warns about each page that does not open with a one-sentence summary; in
  0.4 the warning does not fail the check".
- `wiki/pages/development/scripts.md`, table row "A wiki page changed": "(its `warning:` lines do not fail it; ...)".

A reader is told a missing summary passes the check, and an agent may skip fixing one until the check fails.

## Acceptance criteria
```gherkin
Scenario: the wiki describes the summary check as it runs
  Given wiki/guidelines.md § Checks and wiki/pages/development/scripts.md
  When they are compared with scripts/check-wiki.sh
  Then neither says a missing summary is only a warning
```

## Out of scope
- Changing the rule itself (the summary rule line in `wiki/guidelines.md` § Limits is unchanged).
