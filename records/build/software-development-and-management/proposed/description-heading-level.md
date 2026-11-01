---
id:
title: "Web UI: a description's headings sit under the Description heading"
status: done in TSK-078
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-074]
scope: [web/src/views/TemplateScreen.svelte, web/src/lib/markdown/**, web/tests/description*.test.ts, wiki/pages/web-ui/markdown.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-074 reviewer
approved_by:
---
## Goal
On the template screen a description's own `#` heading renders as an h3, the same level as the card's
"Description" h3, so in the heading outline a screen reader lists the description's headings beside "Description"
instead of under it. A file's preview (h2 screen title, h3 for `#`) is unaffected.

## Acceptance criteria
```gherkin
Scenario: description headings nest under the card heading
  Given a template whose description has #, ## and ### headings
  When I open it
  Then each description heading is one level below the card's "Description" heading, and a file preview's headings are as before
```

## Constraints
- The renderer's safety rules (ADR-018) unchanged.
