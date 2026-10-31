---
id:
title: "Web UI: history entries keep a depth nothing reads"
status: folded into TSK-063
requirement: REQ-002
release: 0.2
milestone:
branch:
depends_on: [TSK-061]
scope: [web/src/lib/routes-history.ts, web/src/App.svelte, web/tests/navigation*.test.ts, wiki/pages/web-ui/screens/addresses.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-061 worker
approved_by:
---
## Goal
Each history entry's state keeps a `depth` (`routes-history.ts`: "for its Back button"), and `App.svelte` counts it
on every open, replace and `popstate`. Its only reader was the UI's Back button, which TSK-061 removed (its scope did
not include `routes-history.ts`). The state, its doc comment and the counting now describe and maintain a value no
behaviour depends on, which misleads the next reader of the history code. Outcome: what an entry keeps is only what
the UI uses, and its comments say so; back, forward and reload behave as before.

## Acceptance criteria
```gherkin
Scenario: an entry keeps only what the UI uses
  Given the web UI's history entries
  When I read what an entry keeps and why
  Then nothing is kept for a Back button the UI no longer has, and back, forward and reload show the same screens
```

## Out of scope
- Any change to addresses or to what back, forward and reload show.
