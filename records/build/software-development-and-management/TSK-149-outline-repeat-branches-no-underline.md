---
id: TSK-149
title: "Web UI outline: repeat branches instead of \"also under\"; names without underline (rc.6 change)"
status: completed
requirement: REQ-008
release: 0.6
milestone: 9
branch: task/TSK-149-outline-repeat-no-underline
depends_on: []
scope: [web/src/lib/outline/**, web/src/lib/ui/Button.svelte, web/tests/outline.test.ts, web/tests/outline-view.test.ts, docs/web-ui.md, wiki/pages/web-ui/lineage/outline/**, wiki/pages/web-ui/lineage/README.md, wiki/pages/development/web-gotchas.md, wiki/pages/web-ui/checks/probing-with-vitest.md]
wiki:
  - wiki/pages/web-ui/lineage/sections.md   # the toggle pattern the outline's fold copies (aria-controls ids)
  - wiki/pages/web-ui/lineage/README.md   # lists this area's pages; to update when behaviour changes
  - wiki/pages/web-ui/checks/probing-with-vitest.md   # probing a diamond; mentions "also under" and is in scope
  - wiki/pages/web-ui/lineage/tests.md   # colour checks and component tests, for the light/dark underline check
  - wiki/pages/web-ui/checks/browser-drivers-0-6.md   # driver of the Library views, for the hover/focus check
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-11-17 — REQ-008 amendment 1)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/lineage/outline/shape.md   # the rules to change: "also under", loops, forks, lines, fold ids
- wiki/pages/web-ui/lineage/outline/README.md   # model, filter and folding files, tests, recursion and CSS gotchas
[worker]
- wiki/pages/development/web-gotchas.md   # web pitfalls (CSP, no inline style); a page in scope

## Goal
After trying rc.6 the owner asked (REQ-008 amendment 1): "Let's remove the "also under" mention. Can we somehow
remove the underline?" A template with two parents appears in the outline under each parent as a normal entry, with
its whole branch each time, so every place reads the same; and template names in the outline are not underlined,
except while the pointer is over a name or it has keyboard focus.

## Acceptance criteria
```gherkin
Scenario: a template with two parents
  Given game-code links godot and release-planning
  When the owner picks Outline
  Then game-code appears under godot and under release-planning in the same way, with no "also under" or
    "also at the top" words, and a template under game-code appears under both places too

Scenario: each place folds on its own
  Given a template with children that appears in two places
  When the owner folds it in one place
  Then only that place's children are hidden; the other place stays open, and every fold toggle still names the
    list it controls by a unique id

Scenario: the filter with repeated branches
  Given the filter matches a template that appears in two places
  When the owner picks Outline
  Then it shows at both places with the path from its base to each

Scenario: names without underline
  When the owner looks at the outline in light and dark
  Then template names are not underlined, and a name is underlined while the pointer is over it or it has focus,
    and it still opens the template's page by click or Tab and Enter

Scenario: unchanged elsewhere
  Then link loops are still shown once with their problem, never repeated without end, forks keep their "forked"
    pill, and names in the list, cards, inherit sections, pages, graph and network look as before
```

## Constraints
- REQ-008 and its amendment 1; REQ-006 and REQ-007 still hold. CSP unchanged (no inline style).
- `.claude/rules/clean-code.md` (200 lines per file).
- Any other use of the shared button looks and behaves as before.

## Out of scope
- The underline anywhere outside the outline (owner chose the outline only).
- Limiting how large a repeated branch can get.

## Testing notes
- A library with a diamond (one template linking two templates that share a base) and a child under the shared
  template; fold each place; the filter on the shared template; hover and keyboard focus on a name; both themes.

## Release notes
- Outline: a template with two parents is shown in full under each, without "also under"; names are underlined only
  on hover or focus.

## Log
- 2026-11-17: from REQ-008 amendment 1 (owner, after trying rc.6). Sent to librarian for references.
- 2026-11-17: librarian references a56953c. Dispatched to worker.
- 2026-11-17: submission 08f14a1. Sent to reviewer (round 1).
  Wiki: must-read wiki/pages/web-ui/lineage/outline/shape.md — the fold toggle's `aria-controls` must name an existing (possibly empty, hidden) `ul`, so per-place ids must stay unique; kept this with `place`-based ids
  Wiki: must-read wiki/pages/web-ui/lineage/outline/README.md — scoped CSS does not reach a child component instance, which is why the underline is a Button prop and not outline CSS
  Wiki: must-read wiki/pages/development/web-gotchas.md — no inline style (CSP); the underline is a class rule in Button's own scoped CSS
  Wiki: updated wiki/pages/web-ui/lineage/outline/shape.md (repeated branches, `place`, loops, the underline)
  Wiki: updated wiki/pages/web-ui/lineage/outline/README.md (place/folding by place, tests, gotcha on restyling the shared Button)
  Wiki: updated wiki/pages/web-ui/lineage/README.md, wiki/pages/web-ui/checks/probing-with-vitest.md ("also under" wording)
  Wiki: missing — no page for the shared ui/Button.svelte (as the librarian noted); I described its new `underline` prop in outline/README.md and shape.md only
  Wiki: saved ~5 min (outline/README.md gotchas)
  Wiki: cost ~0 min
- 2026-11-17: review round 1: PASS (suggestion: docs/web-ui.md:76 says a loop is "shown once", now once per place; nitpick: outline/README.md:26 181-character line; note: repeated branches can grow in deep diamonds, out of scope). Merged into main (c478042); scripts/check.sh ok.
  Wiki: must-read wiki/pages/web-ui/lineage/outline/shape.md — the fold toggle's `aria-controls` must name an existing (possibly empty, hidden) list; checked that per-place ids are unique and resolve to a `UL` at both places of the diamond
  Wiki: must-read wiki/pages/web-ui/lineage/outline/README.md — scoped CSS does not reach a child component instance; confirms why the underline is a `Button` prop rather than outline CSS
  Wiki: read wiki/pages/web-ui/lineage/README.md, wiki/pages/web-ui/checks/probing-with-vitest.md
  Wiki: missing — page for the shared `web/src/lib/ui/Button.svelte` (variants, the new `underline` prop); currently described only inside the outline pages
  Wiki: saved ~5 min (outline/shape.md: loop handling and fold-id rule)
