---
covers: [web/src/lib/lineage/**, web/stub/lineage.ts]
reviewed: 2026-11-17
---
# What a template inherits from, in the UI

The Library cards and a template's page list the `lineage` the API answers (REQ-006 §2a, TSK-132) in two sections
that open and close (amendment 1, TSK-135): direct links and forked-from sources, then templates reached through a
link. The section title says direct or indirect, so those lines carry no pill; a forked source keeps its "forked"
pill and commit (amendment 2, TSK-136).

The data and its order come from the core (`../../core/library/lineage.md`) through `listTemplates` and `getTemplate`
(`../../server/api-contract.md`); the UI never works out a lineage itself, so a template reached both ways is shown
once, as direct, because the answer lists it so. It only groups the answer's lines by kind.

| Item | What it covers |
|---|---|
| `sections.md` | *Inherits directly from* (open) and *Inherits indirectly from* (closed): the split, the toggle, its state |
| `tests.md` | The colour checks, the Chrome check and the component tests |
| `sorting.md` | Sorting Library and Compose by name or by how many templates each inherits from (REQ-007, TSK-137) |
| `graph/` | The Library's graph of the whole library (README: files, drawing; layout: rows, columns, a box) (REQ-007, TSK-138) |
| `graph-gotchas.md` | What drawing the graph ran into: no inline style, the focus ring, Enter in tests, the stub's edges |
| `network.md` | The force-directed network of the library (d3-force): same picture every visit, dragging, less motion (REQ-008, TSK-146) |
| `network-gotchas.md` | What building the network ran into: pointer capture, dimming over lines, hidden labels, the checks, d3-force facts |
| `outline/` | The Library's indented outline (README, shape): bases as roots, branches repeated under each parent, folding per place, loops, the filter's paths (REQ-008, TSK-145, TSK-149) |

## Where it is
| File | What it holds |
|---|---|
| `src/lib/lineage/kinds.ts` | `KIND_PILLS`: the pill (badge tone and word) of each kind that has one: only `forked`, accent (purple, as the card's `copy` badge). `direct` and `indirect` have none (until TSK-136 they had info and neutral pills) |
| `src/lib/lineage/LineageList.svelte` | One line per ancestor in the answer's order: the kind's `Badge` if it has a pill, the name (`Shown`, wraps anywhere), `via <name>` for an indirect one, `at <commit>` for a forked one, `(not in the library)` when `inLibrary` is false. With `open`, a name the library holds is a `link` Button |
| `src/lib/lineage/sections.ts`, `LineageSections.svelte` | The two sections around `LineageList` (`sections.md`) |
| `src/lib/lineage/legend/LineageLegend.svelte` | The legend lines the graph and the network share (TSK-148); each passes its own arrowhead markers (`arrows`) and last line |

- The card and the page each hold the two sections (`sections.md`, "On the card and the page").
- The Library filter still matches names only (`shell/filter.ts`): a card that lists a matching ancestor is hidden.
- The count of a lineage's templates sorts the Library and Compose (`sorting.md`).
