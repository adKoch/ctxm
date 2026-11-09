---
id: TSK-106
title: "Core: JSON 3-way update per key and array entry"
status: submitted
requirement: REQ-005
release: 0.5
milestone: 1
branch: task/TSK-106-json-update
depends_on: [TSK-105]
scope: [crates/core/src/json/**, tests/vectors/json/**, wiki/pages/core/formats/**, wiki/pages/core/history/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-09 — REQ-005 "Approved", plan "Approved")
---
## Must read

## Goal
`ctxm update` of a `.json` file merges per key and per array entry, so a template change arrives and the project's
local edits stay; only the same key changed differently on both sides is a conflict (REQ-005 §3, ADR-020 §5).

## Acceptance criteria
```gherkin
Scenario: a template change and a local edit both stay
  Given a managed .claude/settings.json where I added my own permission locally
  And the template adds a hook in its new version
  When the project is updated
  Then the file has my permission and the new hook, and no conflict

Scenario: an array entry removed by the template
  Given the template's new version drops an array entry it added before, which I did not touch
  When the project is updated
  Then that entry is gone and my own entries stay

Scenario: the same key changed on both sides
  Given I changed "model" locally and the template changed "model" too, to another value
  When the project is updated
  Then the file is conflicted at that key with ctxm's conflict markers, and ctxm resolve can mark it done after I fix it

Scenario: layout and checks
  When an update merges cleanly
  Then key order and indentation are kept as on apply, golden vectors for these cases pass, and scripts/check.sh passes
```

## Constraints
- ADR-020 §4–5; the 3-way merge rule of ADR-004 (never silently overwrite).
- Conflict markers follow the file's line endings and sit on their own lines, as for other formats.
- An invalid side (base, ours or theirs) falls back to the line merge, as TOML does.

## Out of scope
- Unapply (TSK-107). The API, web UI and docs (TSK-108).

## Testing notes
- Golden vectors (base, ours, theirs → expected or expected-conflict) and core unit tests.

## Release notes
- `ctxm update` merges JSON files per key: your edits stay, and only a clash on the same key is a conflict.

## Log
- 2026-11-09: written by the Leader from REQ-005 and ADR-020. Wave 2, milestone 1.
