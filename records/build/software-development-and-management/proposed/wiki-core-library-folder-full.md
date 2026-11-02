---
id:
title: "Wiki: core/library/ is at the 10-item limit; the authoring page lives outside it"
status: to the librarian, milestone 1 maintenance batch
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: []
scope: [wiki/pages/core/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-081 worker
approved_by:
---
## Goal
`wiki/pages/core/library/` holds 10 items (README included), the folder limit, so TSK-081 put its page on planning
an authored template at `wiki/pages/core/authoring.md` instead of next to `writing-copies.md` and
`editing-descriptions.md`, where a reader of the library area looks for it. TSK-082 will add the git side of the same
write. The library pages should be regrouped (for example the three writes in one subfolder) so the authoring pages
sit in the library area, without breaking the `wiki:` and Must read paths of open tasks TSK-082..085.

## Acceptance criteria
```gherkin
Scenario: the authoring pages sit in the library area
  When scripts/check-wiki.sh runs
  Then it passes, and the authoring page is reachable from wiki/pages/core/library/README.md within the library folder tree
```

## Constraints
- Open task items' `wiki:` paths stay valid, or are moved by the Leader at the same time.

## Out of scope
- Any change to what the pages say.

## Testing notes
- `scripts/check-wiki.sh`.

## Release notes
- None.
