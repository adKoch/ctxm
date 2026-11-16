---
id:
title: "Web UI: a template's page shows its forked-from sources twice (Inherits from and Copied from)"
status: proposed
requirement: REQ-006
release: 0.6
milestone:
branch:
depends_on: [TSK-132]
scope: [web/src/views/TemplateScreen.svelte, web/tests/compose.test.ts, wiki/pages/web-ui/lineage.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-132 worker
approved_by:
---
## Goal
Since TSK-132 a template's page lists its forked-from sources in the *Inherits from* card (kind, name, commit, and
whether the library still holds it), and the older *Copied from* card below it lists the same `forked-from` entries
again as raw `<template>@<commit>`. The owner reads the same fact twice on one page. TSK-132 kept *Copied from*
because `web/tests/compose.test.ts` (outside its scope) asserts its heading after a compose.

## Acceptance criteria
```gherkin
Scenario: forked-from sources are shown once on a template's page
  Given a template made by joining two templates by copy
  When the owner opens its page
  Then each source appears once, in the Inherits from section, as forked
```

## Out of scope
- The Library cards; the API.

## Testing notes
- Compose a template copying two sources, open its page: no second list of the same sources.
