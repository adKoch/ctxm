---
covers: [web/src/lib/markdown/**, web/tests/markdown-render.test.ts, web/tests/markdown-preview.test.ts]
reviewed: 2026-11-05
---
# The Markdown preview

Built in TSK-071 (REQ-003 §2.1–2.2, ADR-018 §1): markdown-it, the page's one renderer. What the user sees:
`docs/web-ui.md`, Library and compose.

## The parts (`src/lib/markdown/`)
| File | What it does |
|---|---|
| `render.ts` | `isMarkdownPath` (`.md`, `.markdown`, case ignored); `renderMarkdown`: markdown-it's `default` preset (tables, strikethrough) with `html: false`, no linkify, no typographer |
| `sanitize.ts` | Parses that HTML with `DOMParser` (an inert document) and builds each allowed element anew in the page; any other element leaves its text |
| `MarkdownView.svelte` | The preview, read-only: an `<article aria-label>` filled with `replaceChildren`, never `{@html}`. Descriptions use it too (`description.md`) |
| `headings.ts` | `setMarkdownHeading` / `markdownHeading`: the level a `#` takes in the views below a screen (default 3) |
| `MarkdownFile.svelte` | A whole file: the *Original* / *Preview* switch (two `Button`s with `aria-pressed`, opens on Original) over `CodeView` or `MarkdownView` |

## How each ADR-018 limit is met
- **Raw HTML off:** `html: false` makes markup text.
- **Links:** `md.validateLink` keeps `http:`, `https:` and `mailto:` (`SAFE_LINK`); any other link, a relative one
  included, stays as written. The allowlist checks `href` again, adds `target="_blank" rel="noopener noreferrer"`.
- **Images:** the `image` rule writes `<span class="md-image">alt</span>`; no `img` reaches the page. An image whose
  URL fails `validateLink` (`data:`) stays as its Markdown text.
- **No inline style:** markdown-it puts `style="text-align:…"` on aligned table cells; a core rule turns it into the
  class `md-align-left|center|right`. Fenced code drops its `language-…` class.
- **Hidden characters:** text, inline code, code blocks and alt text go through `visibleHtml`: each hidden character
  (`visible.ts`, tab and line feed kept) becomes `<span class="md-hidden">\u{X}</span>`. A NUL shows as `�`
  (markdown-it, CommonMark), not `\u{0}`.
- **Allowlist:** `p ul ol li blockquote pre hr table thead tbody tr th td code em strong s br a span`, headings,
  the classes above, `ol start` and a safe `a href`; nothing else.
- Headings sit one level below the heading above the text: by default the screen's `h2`, so `#` is an `h3`, down to
  `h6`. `setMarkdownHeading(level)` (`headings.ts`, a Svelte context) changes it while a screen starts:
  `TemplateScreen` sets 4, under the card's `h3` (TSK-078).

## Layout
`MarkdownView`'s `<style>` reaches the built nodes through `:global` under `.markdown`. Long words and code wrap; a
wide table scrolls inside itself (`overflow-x: auto`). Hidden marks use `--color-hidden-char`.

Reading width (TSK-080, REQ-003 §2.7): prose (`p`, `ul`, `ol`, `blockquote`, `.md-h*`) has `max-width: 55ch`, about
80 Geist letters (`ch` is a wider "0"), at the left edge; `table` and `pre` keep the whole width unless nested.

Checking and reviewing it, and the test traps: `../checks/markdown-checks.md`.
