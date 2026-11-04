---
id:
title: "Web UI: web/src/App.svelte is over the 200-line limit"
status: done in TSK-098
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: [TSK-087]
scope: [web/src/App.svelte, web/src/lib/shell/*.svelte, wiki/pages/web-ui/screens/structure.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-087 worker
approved_by:
---
## Goal
`web/src/App.svelte` has 213 lines since TSK-087 (199 before), over the 200 lines of `.claude/rules/clean-code.md`
rule 11; TSK-087 asks before unsaved changes are dropped, which needs the shell's moves, and its scope held no other
shell file, so it went there with an exception comment. The shell holds the addresses and history, the lookup, the
"Not found" screen and the choice of screen, so each new screen or move grows one file. Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: the shell stays within the file limit
  Given the web UI's shell component
  When its lines are counted
  Then it has at most 200 lines, no exception comment is left for it, and the Vitest suite passes unchanged
```

## Out of scope
- What any screen shows or does.

## Release notes
- None (internal clean-up).
