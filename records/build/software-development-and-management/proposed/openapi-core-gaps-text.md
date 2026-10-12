---
id: TSK-nnn
title: The API contract still says the core lacks the pieces TSK-046 added
status: proposed
requirement: REQ-001
release: 0.1
milestone: 4
branch:
depends_on: [TSK-046]
scope: [docs/api/openapi.yaml, docs/api/README.md]
wiki: [wiki/pages/server/api-contract.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-046 worker]
approved_by:
---
## Must read

## Goal
TSK-046 added the core functions the API needed (`Registry::every_project`, `library::compose_link`,
`resolve::plan_resolve_with_content` with its `ResolvePlan` review, a public `apply::risks_of`) and rewrote the
"What the core does not have yet" section of `docs/api/README.md`, the only part of the contract in its scope.
Other text of the contract still describes the gap, so the server worker (TSK-018) and the UI workers read
conflicting guidance:
- `docs/api/openapi.yaml`, `composeTemplate`: "Link: `compose_link` (added by TSK-018, ...)": it exists and is
  TSK-046's.
- `docs/api/openapi.yaml`, `listProjects`: "every template with its projects, which the core cannot list yet
  (`Registry::projects` takes one template ...)": the core lists them with `Registry::every_project`.
- `docs/api/README.md`, the operations table: `listProjects` says "(not in the core yet, below)"; `composeTemplate`
  says "link: see below"; `planResolution` says "`resolve::plan_resolve` with the content in place (below)": they
  can name the functions now.
The outcome wanted: every core function the contract names is the one that exists, with no text saying it is
missing.

## Acceptance criteria
```gherkin
Scenario: the contract names the core as built
  Given the contract in docs/api/
  When it is read for the core function of listProjects, composeTemplate by link and planResolution
  Then it names Registry::every_project, compose_link and plan_resolve_with_content, and no text says they are
    missing or added by another task
```

## Constraints
- Text only; the schemas, paths and examples do not change. `scripts/check-api.sh` still passes.

## Out of scope
- The server itself (TSK-018).

## Testing notes
`grep -n "not in the core yet\|cannot list yet\|added by TSK-018" docs/api/` finds nothing.

## Release notes
(internal) The API contract names the core functions as built.

## Log
