---
id:
title: "Wiki guidelines: the Checks section omits the summary warning"
status: to the librarian, milestone 1 maintenance batch
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-094]
scope: [wiki/guidelines.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-094 worker
approved_by:
---
## Goal
`wiki/guidelines.md` § Checks says `scripts/check-wiki.sh` checks the limits, the front matter and the READMEs.
Since TSK-094 the script also warns about each page that does not open with a one-sentence summary. A reader of the
guidelines does not learn that the summary rule is checked, nor that it is only a warning in 0.4. The file was
outside TSK-094's scope.

## Acceptance criteria
```gherkin
Scenario: the guidelines name every check the script runs
  Given wiki/guidelines.md § Checks
  When it is compared with scripts/check-wiki.sh
  Then it names the summary warning and that it does not fail the check
```

## Out of scope
- Making the warning an error (0.5).
