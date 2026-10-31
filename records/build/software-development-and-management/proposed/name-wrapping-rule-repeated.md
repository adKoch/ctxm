---
id:
title: "Web UI: the name-wrapping rule is repeated in every library screen"
status: folded into TSK-061
requirement: REQ-002
release: 0.2
milestone:
branch:
depends_on: [TSK-058]
scope: [web/src/app.css, web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/src/views/PreviewScreen.svelte, web/src/views/FragmentScreen.svelte, web/src/views/ComposeScreen.svelte, wiki/pages/web-ui/screens/screens-0-2.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-058 reviewer
approved_by:
---
## Goal
Since TSK-058, each of the five library screens sets the same rule in its own `<style>`
(`section :global(.shown) { white-space: pre-wrap; overflow-wrap: anywhere; }`, with the same comment), so names
wrap instead of widening the screen. One page-wide behaviour lives in five copies (clean-code rule 17), and the
project screens (TSK-059) may add more. A later change to how names wrap must find and change every copy, or the
screens drift apart. TSK-058 could not put it in one place: `web/src/app.css` was outside its scope.

## Acceptance criteria
```gherkin
Scenario: one place says how names wrap
  Given the web UI's styles
  When I look for the rule that makes a shown name wrap on a screen
  Then it is set once, and every library screen looks as before at 1280 and 400 px, light and dark
```

## Constraints
- Behaviour unchanged: the preview table still keeps `pre` for its cells.

## Out of scope
- Any change to how names are escaped or shown.
