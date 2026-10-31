---
id:
title: "Web UI: component-colours.css overrides components that are on the tokens now"
status: folded into TSK-062
requirement: REQ-002
release: 0.2
milestone:
branch:
depends_on: [TSK-059]
scope: [web/src/lib/ui/component-colours.css, wiki/pages/web-ui/screens/look.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-059 worker
approved_by:
---
## Goal
`web/src/lib/ui/component-colours.css` puts the colours of 0.1 components on the tokens from outside (`#app .error`,
`#app .diff`, `#app .diff .added`, `.removed`, `.hunk`). Since TSK-059, `ErrorBox.svelte` and `DiffLines.svelte` set
the same tokens in their own styles, so these rules only repeat them, and a later change to a component's colours
is silently overruled by the `#app` rule. TSK-059 could not remove them: the file was outside its scope. The
CodeMirror rules there are still needed.

## Acceptance criteria
```gherkin
Scenario: one place for a component's colours
  Given the web UI's stylesheets
  When I look for the colours of the error box and of diff lines
  Then each is set once, in its component, and both look as before in light and dark
```

## Out of scope
- CodeMirror's overrides; any change of colour.

## Testing notes
- The Vite dev server in light and dark (an error, a local diff); `scripts/check.sh`.

## Release notes
- None (internal clean-up).
