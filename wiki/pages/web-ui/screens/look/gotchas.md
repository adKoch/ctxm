---
covers: [web/src/app.css, web/src/lib/ui/**, web/src/main.ts, web/tests/ui-fonts.test.ts, web/src/lib/Shown.svelte, web/tests/ui.test.ts, web/tests/ui-contrast.test.ts]
reviewed: 2026-11-09
---
# The look: gotchas and fonts

What broke while the look was built (colours of CodeMirror, headings, buttons, the stylesheet, dark mode in Chrome) and
the fonts. Tokens, themes and building blocks: `README.md`.

## Gotchas
- **Overriding CodeMirror's colours:** its generated theme classes (`.ͼ1.ͼ2 .cm-gutters`) outrank a plain
  class. `component-colours.css` prefixes `#app` (the mount point) instead
  of `!important`. CodeMirror does not know the page is dark (no `EditorView.darkTheme`), so its light theme stays
  on; the overrides set its border, background, text, caret and gutters. Selection is the browser's own (no
  `drawSelection`), which follows `color-scheme`; the editors have no active-line highlight. Style
  `.cm-selectionBackground` or `.cm-activeLine` with tokens only once an extension draws them.
- **h1 is smaller than h2 on purpose:** the only `h1` is the shell's app name; each screen's title is its `h2`.
- **Plain buttons** are styled with `:where(button):not(:where(.cm-editor, .cm-mergeView) *)`: zero specificity so
  any class wins, and the merge view's revert arrows keep CodeMirror's look (padding and a min-height would move
  them).
- **Unused components are not in the stylesheet:** Vite bundles a component's `<style>` only once it is imported.
  The building blocks' CSS reaches `dist/` (and the CSP check) when a screen uses them; Svelte puts it into the one
  `.css` file, no `<style>` element.
- **Checking dark in Chrome:** `Emulation.setEmulatedMedia` with
  `features: [{ name: "prefers-color-scheme", value: "dark" }]` before `Page.navigate` (`../../checks/browser-check.md`
  for the driver). Navigating again to the same address can be a hash change only: wait or reload before a screenshot.

## Fonts (TSK-068, ADR-018)
Our own `@font-face` (`font-display: swap`) on the Latin, upright woff2 of `@fontsource-variable/geist` and
`-geist-mono` (52 KB); system fonts stay in the stacks. Italic is synthesised. CodeMirror sets
`monospace` itself: `fonts.css` puts it on `--font-mono`.
