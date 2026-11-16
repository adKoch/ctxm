---
id: TSK-132
title: "Web UI: inherits-from list on Library cards and the template page, coloured by kind"
status: completed
requirement: REQ-006
release: 0.6
milestone: 1
branch: task/TSK-132-template-lineage-ui
depends_on: [TSK-131]
scope: [web/stub/**, web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/src/lib/lineage/**, web/src/lib/api/types.ts, web/src/lib/ui/**, web/tests/library-look.test.ts, web/tests/lineage*.test.ts, web/tests/browse.test.ts, web/tests/helpers.ts, tests/e2e/**/lineage*, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/look/wrapping.md   # where names wrap; long lists must not hide the description
  - wiki/pages/web-ui/screens/structure.md   # web/ layout and conventions for a new lib/lineage folder
  - wiki/pages/web-ui/screens/shell.md   # links that open screens (names open template pages)
  - wiki/pages/web-ui/screens/screens-0-2/library-gotchas.md   # Library card pitfalls
  - wiki/pages/web-ui/screens/look/gotchas.md   # fonts and colour pitfalls
  - wiki/pages/web-ui/screens/shortcuts.md   # the Library filter must keep matching names only
  - wiki/pages/web-ui/checks/ui-testing.md   # happy-dom tests of components
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the contract stub the tests and the UI use; update it for the lineage field
  - wiki/pages/web-ui/checks/browser-check.md   # checking light and dark themes and phone width in a browser
  - wiki/pages/web-ui/README.md   # rules of the web UI
  - wiki/pages/testing/e2e.md   # where the e2e lineage test goes
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-16 — REQ-006 "Approve")
---
## Must read

[worker, reviewer, tester]
- wiki/pages/web-ui/screens/screens-0-2/README.md   # the Library cards and Template page as built (closest model; scope files named in covers)
- wiki/pages/web-ui/screens/look/README.md   # tokens, `--badge-<tone>-*` colours, light and dark, contrast rules for the three kinds

[worker, reviewer]
- wiki/pages/server/api-contract.md   # how API fields reach the UI types (the lineage field of TSK-131)

## Goal
The owner sees on each Library card, and in full on a template's page, which templates it inherits from, with
direct links, indirect links and forked-from sources told apart by colour and by label.

## Acceptance criteria
```gherkin
Scenario: Library card lists direct and indirect links in different colours
  Given game-code links agents-metawork, and agents-metawork links agents-base
  When the owner opens the Library
  Then the game-code card lists agents-metawork as direct and agents-base as indirect via agents-metawork
  And the two kinds have different colours and different text labels

Scenario: Forked-from sources are a third kind
  Given a template made by joining two templates by copy
  When the owner opens the Library and that template's page
  Then both sources are listed as forked, in a third colour with its own label

Scenario: Template page shows the full list and names open templates
  Given a template with direct, indirect and forked-from entries, one forked source no longer in the library
  When the owner opens its page
  Then an "Inherits from" section lists all of them
  And each name opens that template's page, except the missing source, which is shown as plain text

Scenario: Nothing to list
  Given a template with no links and no forked-from sources
  When the owner opens the Library and its page
  Then neither shows an inherits-from section

Scenario: Readable in both themes
  When the Library is shown in the light and in the dark theme
  Then the three kinds' colours meet the UI's contrast rules and the kind is readable without colour
```

## Constraints
- Kind is never shown by colour alone (REQ-006 §2a.1).
- A template reached directly and indirectly is shown once, as direct (REQ-006 §2a.3).
- The Library filter keeps matching names only (REQ-006 §2a.5).
- The Library cards keep their current layout at phone width; a long list must not hide the description.

## Out of scope
- API changes (TSK-131 delivers the data).
- Filtering by lineage; a graph view.

## Testing notes
- Open the Library and the template pages for a library with a linked chain, a diamond, a fork with a deleted
  source, and a template with nothing to list; switch light and dark themes; click the listed names.

## Release notes
- Library cards and template pages show what each template inherits from: direct links, links through another
  template and forked-from sources, each in its own colour.

## Log
- 2026-11-16: TSK-131 merged (ce69ed9). Dispatched to worker on task/TSK-132-template-lineage-ui from main.
- 2026-11-16: submission eafb126. Sent to reviewer (round 1). Worker incident: a browser cleanup loop killed processes matching "m1chrome-" (no other agent was running a browser then).
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/README.md — Library cards are `Card`s labelled "template <name>" with the name as a `link` Button and the description's first line in the body; I added the list under it.
  Wiki: must-read wiki/pages/web-ui/screens/look/README.md — new colours need both themes plus a contrast-test pair, so I reused the existing `--badge-<tone>-*` tones (already checked in both themes) and put the word in the badge so colour is never the only sign.
  Wiki: must-read wiki/pages/server/api-contract.md — a field added to an answer is required in the schema; I typed `lineage` as required (`Lineage | null` on summaries, as the contract says null when template.toml cannot be read).
  Wiki: also used wiki/pages/web-ui/checks/browser-check.md, browser-drivers.md (agents/tester/m1-lib.mjs, CONTRAST probe), screens-0-2/library-gotchas.md (200-line limit), checks/stub-and-tests.md, checks/ui-testing.md (two controls with one text), core/library/lineage.md, core/library/template-toml.md (`[template]` table holds description and forked-from)
  Wiki: created wiki/pages/web-ui/lineage.md
  Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/screens/screens-0-2/README.md, wiki/pages/web-ui/screens/look/README.md, wiki/pages/web-ui/checks/stub-and-tests.md
  Wiki: missing — a Chrome `--user-data-dir` under a long path (the worktree's tmp-task) made the tester's m1-lib.mjs hang at startup; a short `TMPDIR` (mktemp under /tmp) worked. Not written down yet: no page in my scope covers the tester's drivers. The cause (socket path length) is my guess, not confirmed.
  Wiki: saved ~15 min (browser-drivers.md: the ready-made m1-lib.mjs and CONTRAST probe) | cost ~10 min (template.toml layout: description goes in a `[template]` table; the long-path Chrome hang)
  Proposed: records/build/software-development-and-management/proposed/template-page-copied-from-twice.md
- 2026-11-16: review round 1: PASS (non-blocking: shared tokens.css theme helper; h4 without h3 on the card; "Copied from" duplicate → proposed item; process kill by name in browser cleanup). Merged into main.
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2/README.md — Library cards are `Card`s labelled "template <name>" whose name is the only `link` Button; the new list keeps the names in it as plain text, so that still holds.
  Wiki: must-read wiki/pages/web-ui/screens/look/README.md — a new colour needs both themes plus a contrast-test pair; the change uses only existing `--badge-<tone>-*` tones, which `TONES` puts into `ui-contrast.test.ts`, so no new pair is needed.
  Wiki: must-read wiki/pages/server/api-contract.md — a field added to an answer is listed in `required`; `lineage` is required on both `TemplateSummary` (nullable) and `Template`, and the UI types match.
  Wiki: also used wiki/guidelines.md (page front matter, rule lines), crates/core/src/library/lineage.rs (code, to compare the stub's walk)
  Wiki: saved ~5 min (api-contract.md: pointed straight at the TSK-131 `lineage` schema) | cost ~0 min
