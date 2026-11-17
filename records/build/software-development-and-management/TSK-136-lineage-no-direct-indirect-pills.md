---
id: TSK-136
title: "Web UI: no direct/indirect pills inside the inherits sections (forked keeps its pill)"
status: completed
requirement: REQ-006
release: 0.6
milestone: 5
branch: task/TSK-136-lineage-no-direct-indirect-pills
depends_on: []
scope: [web/src/lib/lineage/**, web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/tests/lineage*.test.ts, web/tests/compose.test.ts, web/tests/library-look.test.ts, agents/tester/r06m1-ui.mjs, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/screens-0-2/README.md   # the Library cards and Template page as built
  - wiki/pages/web-ui/screens/look/README.md   # badge tones and contrast rules
  - wiki/pages/web-ui/checks/ui-testing.md   # happy-dom tests of components
  - wiki/pages/web-ui/checks/browser-check.md   # checking light and dark themes and phone width in a browser
  - wiki/pages/web-ui/checks/browser-drivers-0-6.md   # the 0.6 driver (r06m1-ui.mjs) that checks the pills today
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-006 amendment 2)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/README.md   # kinds, labels and the KIND_LOOKS rule this changes
- wiki/pages/web-ui/lineage/sections.md   # the two sections as built in TSK-135

## Goal
Inside "Inherits directly from" and "Inherits indirectly from", direct and indirect entries no longer carry a
"direct"/"indirect" pill, since the section title already says the kind. Forked sources keep their "forked" pill
(REQ-006 amendment 2).

## Acceptance criteria
```gherkin
Scenario: no direct or indirect pill
  Given game-code links agents-metawork, and agents-metawork links agents-base
  When the owner opens the Library and game-code's page, and opens the indirect section
  Then agents-metawork is listed under "Inherits directly from" without a pill
  And agents-base via agents-metawork is listed under "Inherits indirectly from" without a pill

Scenario: forked keeps its pill
  Given a template made by joining two templates by copy, which also links a template
  When the owner opens its card and page
  Then the linked template has no pill, and each forked source has its "forked" pill and commit

Scenario: everything else unchanged
  When the owner uses the sections as in rc.2
  Then default states, toggling, "via", names opening templates, "(not in the library)" and contrast in both
  themes behave as before

Scenario: checks
  When scripts/check.sh runs
  Then every check passes
```

## Constraints
- REQ-006 §2a.1 as amended: the kind is never told by colour alone; the section title or the forked pill says it.
- The made-by-copy "copy" marker on Library card headers is unchanged.

## Out of scope
- API changes; the sections' behaviour; the colour of the "copy" or "forked" pills.

## Testing notes
- Open the Library and template pages for a chain, a diamond and a fork with a deleted source, with every section
  open, in light and dark themes.

## Release notes
- Entries inside the inherits sections no longer repeat "direct"/"indirect"; forked sources keep their pill.

## Log
- 2026-11-17: owner's change request on v0.6.0-rc.2 (REQ-006 amendment 2). References set by the Leader from
  TSK-135. The tester's driver is in scope because it checks the pills. Dispatched to worker.
- 2026-11-17: submission 15aaf39. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — KIND_LOOKS in kinds.ts set each kind's badge tone and word, and LineageList rendered it for every line. That is the one place I changed.
  Wiki: must-read wiki/pages/web-ui/lineage/sections.md — sectionsOf puts direct and forked in the direct section and indirect in the indirect one. Sections are found by aria-label "inherits directly from", which the reworked tests use to assert lines per section.
  Wiki: read wiki/pages/web-ui/lineage/tests.md, wiki/pages/web-ui/checks/browser-drivers-0-6.md
  Wiki: also used agents/tester/r06m1-setup.sh (to run the driver)
  Wiki: updated wiki/pages/web-ui/lineage/README.md, wiki/pages/web-ui/lineage/tests.md, wiki/pages/web-ui/README.md, wiki/pages/web-ui/screens/look/README.md, wiki/pages/web-ui/checks/browser-drivers-0-6.md
  Wiki: saved ~10 min (wiki/pages/web-ui/checks/browser-drivers-0-6.md — nix develop -c node, section selectors, open toggles before checks)
- 2026-11-17: review round 1: PASS (nitpicks: a 179-character comment line in LineageList.svelte:3; an early line break in lineage.test.ts:3). Merged into main.
  Wiki: must-read wiki/pages/web-ui/lineage/README.md — `KIND_LOOKS` in kinds.ts set every kind's badge tone and word, and LineageList rendered it on every line. That was the one place to check for the change, and for leftover references to it.
  Wiki: must-read wiki/pages/web-ui/lineage/sections.md — `sectionsOf` puts direct and forked in the direct section and indirect in the indirect one, and sections carry aria-label "inherits directly from". I used this to confirm the tests check the lines per section and that sections.ts did not need to change.
  Wiki: read wiki/pages/web-ui/lineage/tests.md, wiki/pages/web-ui/checks/browser-drivers-0-6.md, wiki/guidelines.md
  Wiki: saved ~5 min (wiki/pages/web-ui/lineage/sections.md)
