---
id:
title: "Docs: docs/web-ui.md does not say templates can be sorted by how much they inherit"
status: proposed
requirement: REQ-007
release: 0.6
milestone:
branch:
depends_on: [TSK-137]
scope: [docs/web-ui.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-137 worker
approved_by:
---
## Goal
Since TSK-137 the Library (beside its filter) and Compose's template list have a *Sort templates* choice: name A–Z
(the default, not remembered across reloads), fewest inherited first, most inherited first. `docs/web-ui.md`, the
user's page, describes the Library's filter box (about line 24) but not the sort, which was outside TSK-137's scope.
A user reading the docs does not learn the sort exists or what its count includes (direct links, forked sources and
indirect links, each template once; an unreadable template counts 0 and sorts after the other 0s).

## Acceptance criteria
```gherkin
Scenario: the user docs describe the sort
  When the user reads docs/web-ui.md on the Library and Compose
  Then it names the three sort choices, the default, what the count includes and that the choice is not remembered
```

## Constraints
- Docs only; no behaviour change.

## Out of scope
- The graph (TSK-138).
