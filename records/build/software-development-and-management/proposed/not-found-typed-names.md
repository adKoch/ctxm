---
id:
title: "Web UI: the Not found screen shows typed names without the one name rule"
status: done in TSK-066
requirement: REQ-002
release: 0.2
milestone:
branch:
depends_on: [TSK-064]
scope: [web/src/App.svelte, wiki/pages/web-ui/screens/look.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-064 reviewer
approved_by:
---
## Goal
Since TSK-064, a name the user typed is shown through `Shown`'s `typed` prop, which also sets how it wraps
(`look.md`, Where a name wraps). The "Not found" messages in `web/src/App.svelte` (about lines 150-159) still write
`<code class="typed">{typedText(…)}</code>` themselves, with no wrap rule. A third way to show a typed name exists
next to the one rule, and a long typed template, fragment, project or file name there does not wrap the way it
does in Compose or the filter's no-match message.

## Acceptance criteria
```gherkin
Scenario: the Not found screen shows typed names as every other screen does
  Given an address naming a template, fragment, project or file that does not exist, with a long name
  When the Not found screen shows it
  Then the name is shown through the one rule for typed names, with no sideways scroll at 400 px
```

## Constraints
- The messages' texts and the escaping of hidden characters stay as they are.

## Out of scope
- Any other screen.
