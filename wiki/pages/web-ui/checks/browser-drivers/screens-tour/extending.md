---
covers: [scripts/browser/drivers/steps/tour.mjs, scripts/browser/drivers/steps/controls.mjs, scripts/browser/lib/in-page/**, scripts/browser/lib/look.mjs, scripts/browser/lib/focus.mjs, scripts/browser/lib/screens.mjs]
reviewed: 2026-11-29
---
# Adding a screen to the tour

How to add a screen, or another address of one, to the tour the `addresses`, `look` and `keyboard` drivers share,
and what those drivers must keep; what they check is in `README.md`.

## Adding a screen, or an address of one
1. Add `{ name, address, heading }` to `tourOf` in `drivers/steps/tour.mjs`; `name` reads after "the" in a verdict.
2. When the screen shows something the fixtures do not make, add a fixture to `TOUR_FIXTURES`; a template it adds
   is released (`root.release`) before a project applies it. The template version entry
   (`#/template/rust/version/1.0`) uses the release `conflictedProjects` makes; the clash entries use
   `clashedProjects`.
3. Run `scripts/browser-check.sh addresses look keyboard`. A new kind of box that scrolls by itself so the page does
   not joins `SCREEN_BOXES` (`lib/screens.mjs`); one that scrolls on purpose (a graph, an editor) does not.
4. A check of the page's look that runs in the page goes into a file of `lib/in-page/` (no imports, its entry
   exported, typed with the DOM by `scripts/tsconfig.in-page.json`), with its Node side in `lib/look.mjs` or
   `lib/focus.mjs` calling `page.callInPage`. A new check gets a control in `steps/controls.mjs`.

## What must not change
- A verdict reads the page after `openScreen` or `shownScreen`, never after a fixed sleep, and a failing one costs a
  moment, not a timeout: a broken screen must not push the run past its budget.
- The controls run before the screens they guard. A verdict never names the token: `addresses` writes "an address
  holding the token" in its place.
