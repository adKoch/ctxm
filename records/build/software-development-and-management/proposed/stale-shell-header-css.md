---
id:
title: "Web UI: app.css still styles the 0.1 shell header"
status: folded into TSK-061
requirement: REQ-002
release: 0.2
milestone:
branch:
depends_on: [TSK-057]
scope: [web/src/app.css]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-057 worker
approved_by:
---
## Goal
`web/src/app.css` keeps the rules of the 0.1 header (`#app > header`, `#app > header h1`) and a page-wide `nav`
rule (flex, wrap, gap). Since TSK-057 the shell is `src/lib/shell/` with its own scoped styles: no `header` is a
child of `#app` any more, and the `nav` rule applies to the sidebar's and the breadcrumb's navs, where only their
own classes keep it harmless. Dead and stray page-wide rules mislead the next change to the frame. TSK-057 could not
remove them: `app.css` was outside its scope.

## Acceptance criteria
```gherkin
Scenario: no stray shell rules
  Given the web UI's stylesheet
  When I look for rules of the 0.1 header and a page-wide nav rule
  Then there are none, and every screen looks as before at desktop and 400 px widths
```

## Out of scope
- Any change to the frame's look.

## Testing notes
- The Vite dev server at desktop and 400 px widths; `scripts/check.sh`.

## Release notes
- None (internal clean-up).
