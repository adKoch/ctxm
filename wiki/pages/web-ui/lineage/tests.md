---
covers: [web/tests/lineage.test.ts, web/tests/lineage-sections.test.ts, web/tests/lineage-look.test.ts]
reviewed: 2026-11-17
---
# How the lineage is checked

The forked pill is checked against the look's tones, the lists and sections by component tests, and both themes and
phone width in Chrome.

## Colours
Kind is never told by colour alone (REQ-006 §2a.1): the section title says direct or indirect, the "forked" pill's
word says forked (amendment 2, TSK-136). The pill's tone is a look badge tone (`../screens/look/README.md`), whose
pairs `ui-contrast.test.ts` checks for AA in both themes; `lineage-look.test.ts` checks that only `forked` has a pill,
in the accent tone of the card's `copy` badge.
Checked in Chrome (light, dark, 1280 and 400 px) against `ctxm serve` with a chain, a diamond, a fork with a deleted
source and a plain template: no text under 4.5:1, no sideways scroll. The sections (TSK-135) were checked the same
way, on `agents/tester/r06m1-setup.sh`'s library with `m1-lib.mjs`'s `start` (now `scripts/browser/lib/`): defaults,
click, Enter and Space on
the focused toggle (a `keyDown` with `text: "\r"` or `text: " "`), reset after a reload, no CSP violation.

## Component tests
- `lineage.test.ts` checks the lines per section, that only forked lines carry a pill (`.lineage .badge`), and
  links, opening the indirect section where it needs every line.
- `lineage-sections.test.ts` checks the open/closed defaults, toggling per card, the toggle's markup the keyboard
  relies on, the page's sections and the reset on a reload (`reloadApp` with the same stub).
- Find a card or section by its `aria-label` with `helpers.ts` `labelled`: it compares the attribute as text, as
  `button` and `control` do, so a shown
  name's `\` (`game\u{a0}art`) does not break a CSS attribute selector.
- The library comes from `helpers.ts` `linkedStub([[name, links]])` (templates of links only, created in order, or
  saved over a listed one); forked sources come from a compose through the client. The example template
  `game\u{a0}art` (raw NBSP, the contract's) is forked from `art`, which the library lacks: the missing case. The
  stub's lineage: `../checks/stub-and-tests.md`.
- `compose.test.ts` checks, after a compose, that a copied source shows once, as a forked line of the "inherits from"
  card, and that no raw `<template>@` entry is left on the page.
