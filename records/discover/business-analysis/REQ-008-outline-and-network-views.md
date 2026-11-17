---
id: REQ-008
title: Library outline and network views
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-17 — "Approve")
release: 0.6
---

# REQ-008: Outline and network views of the library

Source: the owner on 2026-11-17, after the Leader showed sketches of other ways to present the graph ("before
implementing anything, could you show me other types of presenting a graph view", then "How about something that is
not layered"): "let's introduce another indented outline tree view and force-directed network view"

## 1. Problem
The Library has a list and one layered graph (REQ-007). The owner wants two more ways to see how templates inherit:
an indented outline (compact, readable at any width) and a force-directed network (no layers; groups of related
templates show by themselves).

## 2. Decisions [DECIDED, owner, 2026-11-17, choices as offered]
1. **Release:** "Add to 0.6 as rc.6": "Hold 0.6 until both views are built and tested." Not chosen: accept rc.5 and
   plan this for 0.7.
2. **Switch:** "List, Outline, Graph, Network (Recommended)": "Four choices in the same switch beside the filter; the
   layered graph stays. Starts on List." Not chosen: replace the layered graph with the network.
3. **Simulation:** "Add d3-force (Recommended)": "A small, widely used library (only the force module, not all of d3).
   Less code of our own to maintain." Not chosen: hand-written. This is a new web dependency (ADR to follow).
4. **Stability:** "Same start every time (Recommended)": "A fixed, seeded start so the network opens the same way for
   the same library; dragging moves templates only until reload." Not chosen: remember dragged positions; fresh each
   time.

## 2a. Leader's proposals [APPROVED, owner, 2026-11-17]
1. **Outline shape:** bases are the roots; each template sits under every template it links directly, so a template
   with two parents appears twice, the second time marked "also under …". Forked sources are not nesting: a forked
   template appears under its source with its "forked" pill, like on the cards. Missing templates show as "not in the
   library"; a template in a link loop is shown once with its problem, never repeated without end.
2. **Outline use:** every template with children can be folded and unfolded (all unfolded at first, not remembered);
   names open the template's page; Tab and Enter work. Children are listed in the order of the sort choice, and the
   sort control stays visible in the outline.
3. **Filter in the outline:** a template that matches is shown with the path from its base; the others are hidden.
4. **Network look:** the same marks as the layered graph: links solid and neutral with an arrowhead, forks dashed in
   the accent colour with "forked", a legend, problem marks, "not in the library" boxes, the filter dims. Click or
   Tab and Enter open a template; dragging a box moves it (and its neighbours follow).
5. **Network area:** it fits the screen's width and scrolls inside its own area if needed, like the layered graph; no
   zoom in this requirement. Users who ask for less motion (reduced-motion setting) see the settled picture without
   the animation.
6. **d3-force only:** the dependency is `d3-force` with what it needs (`d3-dispatch`, `d3-quadtree`, `d3-timer`),
   pinned, with its licence in THIRD-PARTY-NOTICES; not the whole of d3.

## 3. Constraints [APPROVED, owner, 2026-11-17]
- No API change: both views use the lineage the API already returns. No change to `template.toml`.
- REQ-006 and REQ-007 (with their amendments) still hold for the list, the cards, the pages and the layered graph.
- Readable in both themes and at phone width without page sideways scroll; kind never told by colour alone.

## 4. Acceptance [APPROVED, owner, 2026-11-17]
```gherkin
Scenario: four views
  When the owner opens the Library
  Then the switch beside the filter offers List, Outline, Graph and Network, and List is chosen

Scenario: the outline
  Given ctxm is a base, agents-base links ctxm, agents-metawork links agents-base, coding links agents-metawork,
    and a template is forked from coding
  When the owner picks Outline
  Then ctxm is a root with agents-base under it, agents-metawork under that, coding under that,
    and the forked template under coding with its "forked" pill
  And a template linking two templates appears under both, the second marked "also under …"
  And folding coding hides what is under it

Scenario: the network
  When the owner picks Network
  Then every template is drawn once, links solid with arrowheads, forks dashed in the accent colour with a legend
  And reloading shows the same picture, and dragging a template moves it until the next reload
  And clicking a template, or Tab and Enter, opens its page

Scenario: problems and the filter in both views
  Given a template linking a missing template, a link loop, and the filter set to "agents"
  Then both views mark the problems and show "not in the library"
  And the outline shows only matching templates with their paths, the network dims the others

Scenario: dependency and checks
  Then d3-force and its parts are pinned with their licences in THIRD-PARTY-NOTICES, and scripts/check.sh passes
```

## 5. Amendment 1 [DECIDED, owner, 2026-11-17, after trying rc.6]
Source: the owner, with a screenshot of the outline: "Let's remove the "also under" mention. Can we somehow remove the
underline?"

1. **No "also under …"** (replaces the second half of §2a.1): "Full entry, branch repeated (Recommended)": "It
   appears under each parent as a normal entry; if it has children, its whole branch is shown again there too. Each
   place reads the same." Not chosen: plain name without children.
2. **No underline on outline names**: "Outline; underline on hover (Recommended)": "Names in the outline have no
   underline; it appears when the pointer is over a name or it has keyboard focus, so it's still clear they open a
   page." Not chosen: never underlined; all template names in the UI.

```gherkin
Scenario: a template with two parents (amendment 1)
  Given game-code links godot and release-planning
  When the owner picks Outline
  Then game-code appears under godot and under release-planning in the same way, with no "also under" words,
    and a template under game-code would appear under both places too

Scenario: outline names (amendment 1)
  When the owner looks at the outline
  Then template names are not underlined, and a name is underlined while the pointer is over it or it has focus
```
