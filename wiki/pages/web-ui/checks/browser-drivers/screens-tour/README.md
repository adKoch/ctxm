---
covers: [scripts/browser/drivers/addresses.mjs, scripts/browser/drivers/look.mjs, scripts/browser/drivers/keyboard.mjs, scripts/browser/drivers/steps/tour.mjs, scripts/browser/drivers/steps/controls.mjs, scripts/browser/drivers/steps/hostile.mjs, scripts/browser/lib/look.mjs, scripts/browser/lib/focus.mjs, scripts/browser/lib/in-page/**]
reviewed: 2026-11-29
---
# The screens tour: addresses, look and keyboard

Three drivers visit every kind of screen by its address and check what `.claude/rules/web-ui.md` rules 7, 10, 11 and 12
ask of each, in the flake's Chromium; this page says what they check and how to add a screen to them.

## What they check
- **The tour** (`drivers/steps/tour.mjs`): one screen of each kind, as `{ name, address, heading }`, on the root
  `TOUR_FIXTURES` make (the conflicted projects, the hostile project and the clash projects of
  `fixtures/clashes.mjs`). Among them a template at a release (`#/template/rust/version/1.0`), the incoming changes
  with a clash and with clashes not read, and a draft with a clash. `openScreen` (`lib/screens.mjs`) opens a
  screen by its address and waits for its title and text.
- **`addresses`**: each screen reloaded keeps its address and its text; then history back over the whole tour and
  forward again comes to each screen showing what it showed; the token is in no address, history entry or text (each
  entry the walk comes to is read as it is shown). The history must hold the blank page the browser starts on and one
  entry per screen, so the tour's first screen must stay where the app lands. It names the entries it read
  ("18 of 18 …").
- **`look`**: both schemes, at 1280 px and as a 360 px phone: `lowContrastTexts` finds no text below 4.5:1 (3:1 large;
  an area nothing paints is measured against the system colour Canvas, as a planted control shows), and at 360 px
  `sidewaysScrolling` finds neither the page nor `main` wider inside than shown. `main` scrolls by itself so that the
  page never does (`web/src/lib/shell/Frame.svelte`), so the page alone would always pass. A screenshot of every screen
  goes to the shots folder.
- **`keyboard`**: on each screen, Tab until the focus comes round to the first stop (`tabStops`); each stop must draw an
  outline or a shadow it did not draw before it had focus (`lib/in-page/focus.mjs`; a box around it counts, as
  CodeMirror's editor draws its focus there). On the Library, Tab reaches the sidebar's three sections; Enter on a link
  follows it. It names its count.
- **Hostile names**: each of the three expects the hostile project's name escaped, no raw RLO or ZWSP on its
  screen (`steps/hostile.mjs`, shared with `hostile-names`).
- **Controls** (`steps/controls.mjs`), as the CSP control: before its screens `look` plants a faint text and a wide
  box, `keyboard` a button without a focus ring, each set by the DOM's style properties, which the CSP allows; the
  check must see it, or a check gone blind would pass every run. `look` also expects the two schemes to paint the
  page differently, and the phone's window to be 360 px wide.

## Seeded breaks they failed on (2026-11-27, the tour of 14 screens; it has 18 since 2026-11-29)
Each break was a script injected into every document of the tab (`Page.addScriptToEvaluateOnNewDocument`):
- a reload that replaced the address with `#/library`: `addresses` failed 13 reloads and every step back and
  forward (39 verdicts, in 39 s);
- `h2 { color: #aaa }`: `look` failed the 28 light-scheme screens;
- a title 520 px wide below 400 px: `look` failed the 28 phone screens (`main 524 > 336`);
- `:focus-visible { outline: none }`: `keyboard` failed all 14 screens.

## Pages here
| Item | What it covers |
|---|---|
| `extending.md` | Adding a screen or a version's address to the tour, a new check of the page's look, what must not change |
