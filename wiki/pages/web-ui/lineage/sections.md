---
covers: [web/src/lib/lineage/sections.ts, web/src/lib/lineage/LineageSections.svelte]
reviewed: 2026-11-17
---
# The direct and indirect sections

A lineage is shown as *Inherits directly from*, open at first, and *Inherits indirectly from*, closed at first, each
opened and closed by its heading (REQ-006 amendment 1, TSK-135).

- `sectionsOf` (`sections.ts`) puts `direct` and `forked` ancestors in the direct section and `indirect` ones in the
  indirect section, keeping the answer's order inside each. A section with nothing in it is left out: a template
  with only direct links has no indirect section, and one with nothing to list has neither (the card or page then
  shows no inherits-from section at all, below).
- `LineageSections.svelte` renders each section as a `section` whose `aria-label` is its title in lower case
  ("inherits directly from"), with an `h3` or `h4` (`level`) holding a `<button type="button">`: the title as its
  text, `aria-expanded`, and `aria-controls` naming the `div` under it (ids from `$props.id()`). The `LineageList`
  is rendered only while the section is open.
- The open state lives in the component instance, keyed by section: each card opens and closes on its own (the
  Library's `{#each}` is keyed by name, so filtering keeps it), and nothing is kept across a reload or in the address.
- The toggle is a plain `button` styled in the component (muted text, no border, the global `:focus-visible`
  ring), not a `Button`. Its ▸/▾ marker is a `::before` with empty alt text (`content: "\25B8" / ""`): screen
  readers read the title and the expanded state only, and the button's text stays exactly the title, which tests
  click by (`click(root, "Inherits indirectly from")`).
- A native button gives the keyboard for free (Tab, then Enter or Space). happy-dom does not turn those keys into a
  click, so the tests check the markup and a browser check presses the keys (`tests.md`).

## On the card and the page
- **Library card:** under the description (and the problem), a `section.inherits` (`aria-label` "inherits from")
  holding the sections at `level` 4, names as plain text: the card's name stays its one link button (the section
  toggles are the only other buttons), and the description is never pushed below the list. Shown only when
  `lineage` is not null and has ancestors.
- **Template page:** an "inherits from" card (`label`, no header) after *Description* holding the sections at
  `level` 3, names opening their template page; a missing source stays plain text. `lineage.problem` (a broken
  link, a cycle) is a `.problem` line in it; the card shows when there are ancestors or a problem. It is the page's
  only list of the `forked-from` sources: the older *Copied from* card (the raw `<template>@<commit>` entries) was
  dropped (TSK-133), and the page no longer reads `forkedFrom`.
