---
release: v0.6.0-rc.6
plan: records/transition/release-management/v0.6-plan.md
requirement: REQ-006 (with amendments 1 and 2), REQ-007 (with amendment 1), REQ-008
commit: tag v0.6.0-rc.6 on a951289 (final testing on 8d2d7a9; after it only the tester's driver and wiki upkeep)
status: changes requested (owner, 2026-11-17 — REQ-008 amendment 1) — superseded by rc.7
approved_by:
supersedes: REL-v0.6.0-rc.5.md (owner added REQ-008, 2026-11-17)
---

# Release candidate v0.6.0-rc.6: outline and network views

Everything in rc.5 (REL-v0.6.0-rc.5.md), plus what you asked for after seeing the sketches (REQ-008): the Library's
switch beside the filter now offers **List, Outline, Graph and Network**, and starts on List.

- **Outline** (TSK-145): an indented tree. Bases are at the top; each template sits under every template it links, and
  a second place is one line marked "also under …", so a branch is never repeated. Forked templates sit under their
  source with the "forked" pill. Missing templates show "not in the library"; a loop is shown once with its problem.
  Every branch can be folded (all open at first). The sort applies; the filter keeps matches with their path.
- **Network** (TSK-146): a force-directed picture with no layers; related templates group by themselves. Same marks
  as the graph (solid grey links, dashed purple forks, legend, problem marks). It opens the same way on every visit;
  dragging a box moves it and its neighbours until you reload. With reduced motion it shows the settled picture.
- **Switch** (TSK-147): filter and sort carry across views; the sort shows with List and Outline. At phone width the
  buttons wrap under the filter. The user guide describes both new views.
- **One legend** for the graph and the network (TSK-148, a correction): no visible change.

## Scope
- **Tasks since rc.5:** TSK-145 (review round 2), TSK-146 (round 2), TSK-147, TSK-148 (round 1). No defects.
- **New dependency:** `d3-force` 3.0.0 with `d3-dispatch`, `d3-quadtree`, `d3-timer` (all ISC), as you chose in
  ADR-021; bundled into the page, listed in THIRD-PARTY-NOTICES. The page's CSP is unchanged.
- **Unchanged:** the API, the CLI, the version (`ctxm 0.6.0`), the list, the cards, the layered graph.

## Results
- `scripts/check.sh`: all six steps `ok`.
- Final testing at 8d2d7a9, no defects: a new Chrome driver ran 160 checks on the built binary, all passing, in light
  and dark at 390 and 1280 px:
  - the four views, filter and sort across them, keyboard use in each;
  - the outline's chain, two parents, fork, missing and loop cases, folding and order;
  - the network's same picture after reload, drag (moves exactly with the pointer), reduced motion, opening;
  - both legends identical apart from their last line; no CSP violations, and outside loads refused.
- Every earlier 0.6 browser script passed again (119 checks); `ctxm --version` prints `ctxm 0.6.0`; release scenarios
  have no failures; the built page contains `d3-force`.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Run this RC | `nix run "git+file:///home/adam/projects/context-manager?ref=refs/tags/v0.6.0-rc.6" -- serve --port 0`, open the printed address | the UI loads on List |
| 2 | Four views | Look at the switch beside the filter | List, Outline, Graph, Network |
| 3 | Outline | Pick *Outline*; fold and unfold a template with children; click a name | the tree from bases down; folding hides and shows its children; the name opens the template |
| 4 | Network | Pick *Network*; drag a box; reload and pick *Network* again | templates group by links; the box and its neighbours follow the drag; after reload the first picture is back |
| 5 | Filter and sort across views | Type part of a name, pick a sort, switch through all four | the filter stays; the outline shows matches with their path; graph and network dim the rest |
| 6 | Phone width and themes | Narrow the window; switch theme | the buttons wrap under the filter; everything readable |
| 7 | Everything builds | `scripts/check.sh` | six steps `ok` |

## Important decisions and trade-offs
- All rc.1–rc.5 decisions still hold (REL-v0.6.0-rc.1.md to REL-v0.6.0-rc.5.md).
- **Your four choices (REQ-008):** in 0.6 as rc.6; four views with the layered graph kept; `d3-force` (ADR-021); the
  same picture on every visit.
- **Outline:** a template with two parents shows its branch once; later places are one "also under …" line. A
  missing template sits at the top level, after the real templates.
- **Network:** lines can pass behind other boxes (unlike the layered graph), and a "forked" label can be hidden that
  way; dragging the box aside shows it. A filtered-out box dims only its text and border, so lines don't show
  through it. Tab order is by name.
- **Switching views resets** folded branches and dragged boxes; filter and sort are kept.
- Wiki follow-ups for later (no effect on use): two more wiki pages near their length limit, and about 49 older
  pages to re-check against changed code (0.7).
