---
release: v0.6.0-rc.4
plan: records/transition/release-management/v0.6-plan.md
requirement: REQ-006 (with amendments 1 and 2), REQ-007
commit: tag v0.6.0-rc.4 on 6c299da (final testing round 2 on 895f318; after it only the tester's driver and wiki upkeep)
status: changes requested (owner, 2026-11-17 — REQ-007 amendment 1, TSK-143, TSK-144)
approved_by:
supersedes: REL-v0.6.0-rc.3.md (owner added REQ-007, 2026-11-17)
---

# Release candidate v0.6.0-rc.4: sort by inheritance, and a library graph

Everything in rc.3 (REL-v0.6.0-rc.3.md), plus what you asked for on 2026-11-17 (REQ-007):

- **Sort templates** beside the Library's filter, and at the top of Compose's template list:
  - *Name A–Z* is the default, as before.
  - *Fewest inherited first* and *Most inherited first* order by how much a template inherits.
  - The count is everything it inherits from: direct links, forked sources and indirect links, each template once.
    A base counts 0; a template that cannot be read counts 0 and comes after the other 0s.
  - Ties sort by name. The filter keeps the sort; a reload goes back to name. Each screen has its own choice.
- **A graph of the library**: a *List / Graph* switch beside the filter.
  - Every template is a box, with bases in the top row and each template below what it inherits from.
  - Links are solid arrows; forks are dashed lines labelled "forked", with a legend.
  - A problem (a loop, a missing link) is marked with a red border and a "problem" badge; a missing template is a
    dashed box saying "not in the library".
  - The filter dims boxes that don't match. Click a box, or Tab to it and press Enter, to open the template.
  - Lines never pass behind a box they don't belong to; the graph scrolls inside its own area when it is wide.
- **The user guide** (`docs/web-ui.md`) now describes the inherits sections, the sort and the graph.

## Scope
- **Tasks since rc.3:** TSK-137 (sort), TSK-138 (graph), TSK-139 (user guide), TSK-140 and TSK-141 (fixes for
  DEF-006 and DEF-007 from the first round of final testing), TSK-142 (a correction to the graph's line routing
  found in review). All passed review in round 1.
- **Defects:** DEF-006 (sort pushed far from the filter in wide windows) and DEF-007 (fork lines running behind
  boxes); both fixed and closed after the retest.
- **Unchanged:** the API, the CLI and the version (`ctxm 0.6.0`).

## Results
- `scripts/check.sh`: all six steps `ok`.
- Final testing round 2 at 895f318:
  - both defects retested and fixed: the switch sits 16 px from the filter at 1280–2560 px; no graph line passes
    behind a box at 390, 1280 or 2560 px, in light and dark;
  - every REQ-007 scenario passed again (counts, sort orders, filter and reload, Compose, graph, keyboard, problems,
    filter dimming, both themes, phone width);
  - all earlier 0.6 browser scripts pass (sections, pills, forks).
- `ctxm --version` prints `ctxm 0.6.0`; the release scenarios script: 31 ok, no failures.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Run this RC | `nix run "git+file:///home/adam/projects/context-manager?ref=refs/tags/v0.6.0-rc.4" -- serve --port 0`, open the printed address | the UI loads |
| 2 | Sort | In the Library, pick *Fewest inherited first*, then *Most inherited first* | bases (e.g. agents-base) first, then the most-inheriting templates last; reversed for *Most* |
| 3 | Sort and filter | Type part of a name in the filter, then reload | the sort is kept while filtering; after the reload it is *Name A–Z* again |
| 4 | Compose | Open Compose, sort its template list | same order as the Library for that choice |
| 5 | Wide window | Make the window as wide as you can | the List/Graph switch and the sort sit right next to the filter |
| 6 | Graph | Switch to *Graph* | bases at the top; solid arrows for links, dashed "forked" lines for forks; no line behind another box |
| 7 | Graph use | Type in the filter; click a box; Tab to a box and press Enter | non-matching boxes dim; the template's page opens |
| 8 | User guide | Read the Library part of `docs/web-ui.md` | it describes the sections, the sort and the graph as you see them |
| 9 | Everything builds | `scripts/check.sh` | six steps `ok` |

## Important decisions and trade-offs
- All rc.1–rc.3 decisions still hold (REL-v0.6.0-rc.1.md to REL-v0.6.0-rc.3.md).
- **A template both linked and forked from counts once** in the sort ("each template once", REQ-007 §2a.2).
- **Compose had no filter box.** I had said it did; it keeps its own sort control instead, as you approved
  (REQ-007 §5).
- **Missing templates in the graph** sit one row above the highest template that names it, not in the top row:
  in the top row their lines crossed other boxes. Templates that exist and inherit from nothing are in the top row.
- **The graph is hand-drawn SVG**, with no new library dependency. In a loop, one link is left out when placing rows,
  but it is still drawn.
- **Sort and graph choices are not remembered** across reloads, like the sections.
- Known small leftovers, no effect on use: a code comment about the graph's margin is out of date, and one label
  sits on two side-by-side fork lines from the same template (the tester judged it not a defect).
