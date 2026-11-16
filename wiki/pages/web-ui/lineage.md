---
covers: [web/src/lib/lineage/**, web/tests/lineage.test.ts, web/tests/lineage-look.test.ts, web/stub/lineage.ts]
reviewed: 2026-11-16
---
# What a template inherits from, in the UI

The Library cards and a template's page list the `lineage` the API answers (REQ-006 §2a, TSK-132): direct links,
templates reached through a link, and forked-from sources, each told apart by a word and a colour.

The data and its order come from the core (`../core/library/lineage.md`) through `listTemplates` and `getTemplate`
(`../server/api-contract.md`); the UI never works out a lineage itself, so a template reached both ways is shown once,
as direct, because the answer lists it so.

## Where it is
| File | What it holds |
|---|---|
| `src/lib/lineage/kinds.ts` | `KIND_LOOKS`: each kind's badge tone and word. `direct` info (blue), `indirect` neutral (grey), `forked` accent (purple, as the card's `copy` badge) |
| `src/lib/lineage/LineageList.svelte` | One line per ancestor in the answer's order: the kind's `Badge`, the name (`Shown`, wraps anywhere), `via <name>` for an indirect one, `at <commit>` for a forked one, `(not in the library)` when `inLibrary` is false. With `open`, a name the library holds is a `link` Button |

- **Library card:** under the description (and the problem), a `section.inherits` (`aria-label` "inherits from")
  with an `h4` *Inherits from* and the list, names as plain text: the card's own name stays its one button, and the
  description is never pushed below the list. Shown only when `lineage` is not null and has ancestors.
- **Template page:** an *Inherits from* card (`label` "inherits from") after *Description*, names opening their
  template page; a missing source stays plain text. `lineage.problem` (a broken link, a cycle) is a `.problem`
  line in it; the card shows when there are ancestors or a problem. It is the page's only list of the
  `forked-from` sources: the older *Copied from* card (the raw `<template>@<commit>` entries) was dropped (TSK-133),
  and the page no longer reads `forkedFrom`.
- The Library filter still matches names only (`shell/filter.ts`): a card that lists a matching ancestor is hidden.

## Colours
Kind is never told by colour alone (REQ-006 §2a.1): the badge's word says it. The tones are the look's badge tones
(`screens/look/README.md`), whose pairs `ui-contrast.test.ts` checks for AA in both themes; `lineage-look.test.ts`
checks that the three kinds have different words, use only those tones, and get different colours in each theme.
Checked in Chrome (light, dark, 1280 and 400 px) against `ctxm serve` with a chain, a diamond, a fork with a deleted
source and a plain template: no text under 4.5:1, no sideways scroll.

## Tests
`lineage.test.ts` builds its library with `helpers.ts` `linkedStub([[name, links]])` (templates of links only,
created in order, or saved over a listed one) and composes through the client for forked sources. The example
template `game\u{a0}art` (raw NBSP, the contract's) is forked from `art`, which the library lacks: the missing case.
The stub's lineage: `checks/stub-and-tests.md`. `compose.test.ts` checks, after a compose, that a copied source shows
once, as a forked line of the *Inherits from* card, and that no raw `<template>@` entry is left on the page.
