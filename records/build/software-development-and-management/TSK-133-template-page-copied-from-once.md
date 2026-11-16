---
id: TSK-133
title: "Web UI: a template's page lists forked-from sources once (drop the Copied from card)"
status: completed
requirement: REQ-006
release: 0.6
milestone: 2
branch: task/TSK-133-template-page-copied-from-once
depends_on: []
scope: [web/src/views/TemplateScreen.svelte, web/tests/compose.test.ts, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/screens-0-2/README.md   # the template page's cards and what they show
  - wiki/pages/web-ui/screens/structure.md   # web/ layout and test conventions
  - wiki/pages/web-ui/screens/screens-0-2/library-gotchas.md   # Library card pitfalls; its made-by-copy marker stays
  - wiki/pages/web-ui/compose/README.md   # compose.test.ts: what the compose tests assert
rounds: { review: 1/3, defect: 0/3 }
found_by:
  - TSK-132 worker
approved_by: adam koc (chat, 2026-11-16 — asked whether to drop the old "Copied from" card: "Drop it")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage.md   # the Inherits from card and the Copied from card to drop; update its text and Tests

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

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Out of scope
- The Library cards; the API.

## Testing notes
- Compose a template copying two sources, open its page: no second list of the same sources.

## Constraints
- The made-by-copy marker on Library cards stays as it is.

## Release notes
- A template's page lists its forked-from sources once, under Inherits from; the old Copied from card is gone.

## Log
- 2026-11-16: from proposed/template-page-copied-from-twice.md (found by the TSK-132 worker); owner: "Drop it".
- 2026-11-16: references set by the librarian (1ef839e). Dispatched to worker on task/TSK-133-template-page-copied-from-once.
- 2026-11-16: submission b4be567. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage.md — the page said the template page's Inherits from card was followed by the older Copied from card (raw `forked-from` entries), kept only because compose.test.ts read it. That told me what to remove and which test to rewrite.
  Wiki: updated wiki/pages/web-ui/lineage.md (the template page now lists forked-from sources only in Inherits from; the Tests section says what compose.test.ts checks)
  Wiki: read wiki/pages/web-ui/checks/stub-and-tests.md (grep only, no change needed)
  Wiki: saved ~5 min (wiki/pages/web-ui/lineage.md)
- 2026-11-16: review round 1: PASS (nitpick: lineage.md lines 25-27 describe history; for the librarian). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage.md — the template page's Inherits from card has `label` "inherits from", and the older Copied from card was kept only because compose.test.ts read it. That told me which selector the new test uses and that no other reader of the card existed.
  Wiki: read wiki/pages/web-ui/checks/stub-and-tests.md (grep only, for `forkedFrom`)
  Wiki: saved ~3 min (wiki/pages/web-ui/lineage.md)
