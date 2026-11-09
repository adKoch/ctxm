---
id: TSK-107
title: "Core: JSON unapply takes the template's keys and entries out"
status: submitted
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-107-json-unapply
depends_on: [TSK-106]
scope: [crates/core/src/unapply/restore.rs, crates/core/src/unapply/tests/**, crates/core/src/json/**, tests/vectors/json/**, wiki/pages/core/history/**, wiki/pages/core/formats/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read

## Goal
`ctxm unapply` of a `.json` file takes out what the template put in (keys and array entries) and keeps the project's
own keys and entries and its local edits, as Markdown does section by section (REQ-005 §3, ADR-020 §6, ADR-016).

## Acceptance criteria
```gherkin
Scenario: the template's part comes out
  Given a .mcp.json that had my server "a" before the template added server "b", and I since added server "c"
  When I unapply the template
  Then the file has "a" and "c" and not "b"

Scenario: array entries come out, mine stay
  Given permissions.allow with my entry and the template's entries
  When I unapply
  Then only my entry is left

Scenario: a value the template overrode comes back
  Given json-override changed "model" from my value, and I did not edit it since
  When I unapply
  Then "model" has my original value

Scenario: a clash is shown, never lost
  Given I edited a key the template's part also set
  When I unapply
  Then the result keeps my edit or is a conflict at that key, never silently dropped; golden vectors and scripts/check.sh pass
```

## Constraints
- ADR-016 (unapply restores fully, keeps local edits where they merge) and ADR-020 §6.
- Other formats unapply exactly as before.

## Out of scope
- The API, web UI and docs (TSK-108).

## Testing notes
- Golden vectors for unapply cases and core unit tests.

## Release notes
- `ctxm unapply` takes a template's keys and entries out of JSON files and keeps yours.

## Log
- 2026-11-09: written by the Leader from REQ-005 and ADR-020. Wave 3, milestone 1.
