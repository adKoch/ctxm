---
covers: [web/src/app.css, web/src/lib/ui/**, web/src/main.ts, web/tests/ui-fonts.test.ts, web/src/lib/Shown.svelte, web/tests/ui.test.ts, web/tests/ui-contrast.test.ts]
reviewed: 2026-10-31
---
# The look: tokens, themes and building blocks

Built in TSK-055 (REQ-002 §2.2): hand-written CSS, nothing loaded from outside the page. Fonts since TSK-068 (below).

## Where it lives
| File | What it holds |
|---|---|
| `src/lib/ui/tokens.css` | Custom properties: `--space-1..6`, `--text-sm..2xl`, `--font-sans`, `--font-mono`, `--radius*`, `--color-*`, `--badge-<tone>-*`. Light in `:root`, dark in `@media (prefers-color-scheme: dark)`. |
| `src/app.css` | Imports the three CSS files; base styles of the elements every screen uses (headings, links, code, tables) and the 0.1 classes (`.muted`, `.tag`, `.problem`, ...); no rule for the frame (`shell.md`) |
| `src/lib/ui/controls.css` | Plain `button`, fields, `fieldset` on the tokens |
| `src/lib/ui/component-colours.css` | CodeMirror's own colours, put on the tokens. Our components (`ErrorBox`, `DiffLines`, ...) set their colours in their own `<style>` only |
| `src/lib/ui/status.ts` | `Tone`s and `STATE_TONES`: each file state's tone, no two alike |
| `src/lib/ui/fonts/fonts.css` | The `@font-face` rules, imported by `main.ts`; CodeMirror's font |
| `Button`, `Card`, `Badge`, `StatusBadge`, `PageHeader` | The building blocks (below) |

## Building blocks
- `Button`: `variant` `primary` (the screen's main action), `secondary` (default), `danger`, `link`; takes a
  button's attributes except `class` and `style`; `type` defaults to `button`.
- `Card`: a `<section>` with optional `header` snippet and `label` (its `aria-label`; tests find a card by it), body
  as children.
- `Badge` (`tone`, word as children) and `StatusBadge` (`state`): the state's word is always the text, so colour is
  never the only sign (REQ-002 §4).
- `PageHeader`: `title` snippet (rendered in the screen's `h2`, with `id` for `aria-labelledby`), optional
  `subtitle` and `actions`; actions wrap under the title in a narrow window.

A new colour goes into `tokens.css` in both themes as a 6-digit hex value, with its pair added to
`tests/ui-contrast.test.ts`, which checks every text pair for 4.5:1 and the focus ring, warning bar and field
borders for 3:1 (WCAG AA) in both themes. Components use `var(--...)` only, no literal colours.

## Where a name wraps
Once for every screen, not per screen: `wrapping.md`.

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
- **Checking dark in Chrome:** `Emulation.setEmulatedMedia` with `features: [{ name: "prefers-color-scheme", value:
  "dark" }]` before `Page.navigate` (`../checks/browser-check.md` for the driver). Navigating again to the same address can
  be a hash change only: wait or reload before a screenshot.

## Fonts (TSK-068, ADR-018)
Our own `@font-face` (`font-display: swap`) on the Latin, upright woff2 of `@fontsource-variable/geist` and
`-geist-mono` (52 KB); system fonts stay in the stacks. Italic is synthesised. CodeMirror sets
`monospace` itself: `fonts.css` puts it on `--font-mono`.
