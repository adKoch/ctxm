---
covers: [web/src/app.css, web/src/lib/ui/**, web/src/main.ts, web/tests/ui-fonts.test.ts, web/src/lib/Shown.svelte, web/tests/ui.test.ts, web/tests/ui-contrast.test.ts]
reviewed: 2026-11-28
---
# The look: tokens, themes and building blocks

Built in TSK-055 (REQ-002 §2.2): hand-written CSS, nothing loaded from outside the page. Fonts since TSK-068
(`gotchas.md`).

## Where it lives
| File | What it holds |
|---|---|
| `src/lib/ui/tokens.css` | Custom properties: `--space-1..6`, `--text-sm..2xl`, `--font-sans`, `--font-mono`, `--radius*`, `--color-*`, `--badge-<tone>-*`. Light in `:root`, dark in `@media (prefers-color-scheme: dark)`. |
| `src/app.css` | Imports the three CSS files; base styles of the elements every screen uses (headings, links, code, tables) and the 0.1 classes (`.muted`, `.tag`, `.problem`, ...); no rule for the frame (`../shell.md`) |
| `src/lib/ui/controls.css` | Plain `button`, fields, `fieldset` on the tokens |
| `src/lib/ui/component-colours.css` | CodeMirror's own colours, put on the tokens. Our components (`ErrorBox`, `DiffLines`, ...) set their colours in their own `<style>` only |
| `src/lib/ui/status.ts` | `Tone`s and `STATE_TONES`: each file state's tone, no two alike |
| `src/lib/ui/fonts/fonts.css` | The `@font-face` rules, imported by `main.ts`; CodeMirror's font |
| `Button`, `Card`, `Badge`, `StatusBadge`, `PageHeader`, `WarningNote` | The building blocks (below) |

## Building blocks
- `Button`: `variant` `primary` (the screen's main action), `secondary` (default), `danger`, `link`; takes a button's
  attributes except `class` and `style` (no inline style: the CSP); `type` defaults to `button`. `underline` (`always`,
  default, or `hover`) is for a `link`: `hover` underlines it only while hovered or focused, by a class of the button's
  own, as a parent's scoped CSS cannot reach it (the outline's names, TSK-149; `../../lineage/outline/README.md`).
- `Card`: a `<section>` with optional `header` snippet and `label` (its `aria-label`; tests find a card by it), body
  as children.
- `Badge` (`tone`, word as children) and `StatusBadge` (`state`): the state's word is always the text, so colour is
  never the only sign (REQ-002 §4).
  A forked source in a template's lineage uses the accent tone too; direct and indirect ones have no pill
  (`../../lineage/README.md`). The graph's fork lines and "forked" labels take the same `--badge-accent-text`
  (`../../lineage/graph-gotchas.md`).
- `WarningNote` (`role` `status` or `note`, words as children, an optional `hook` class to find it by): a warning
  paragraph apart from the cards, a warning bar on the warning tone's colours. It is the one source of the bar: the
  draft's library-moved note, a file left behind, clashes not read, `WithheldNote` (hook `withheld`) and the
  fragment screen's executable mark (hook `mark`). A hook is for tests, but a global rule of its name still matches:
  `.mark` in `app.css` sets a colour, which the note's more specific scoped rule overrides.
- `PageHeader`: `title` snippet (rendered in the screen's `h2`, with `id` for `aria-labelledby`), optional
  `subtitle` and `actions`; actions wrap under the title in a narrow window.

A new colour goes into `tokens.css` in both themes as a 6-digit hex value, with its pair added to
`tests/ui-contrast.test.ts`, which checks every text pair for 4.5:1 and the focus ring, warning bar (on the page and on
a `WarningNote`), field borders and the graph's lines for 3:1 (WCAG AA) in both themes. Components use `var(--...)`
only, no literal colours.

## Where a name wraps
Once for every screen, not per screen: `wrapping.md`.

Gotchas (CodeMirror colours, headings, buttons, the stylesheet, dark mode in Chrome) and the fonts (TSK-068, ADR-018):
`gotchas.md`.
