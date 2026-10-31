---
covers: [web/src/lib/markdown/**, web/tests/markdown-render.test.ts, web/tests/markdown-preview.test.ts]
reviewed: 2026-10-31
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
| `MarkdownFile.svelte` | A whole file: the *Original* / *Preview* switch (two `Button`s with `aria-pressed`, opens on Original) over `CodeView` or `MarkdownView` |

## How each ADR-018 limit is met
- **Raw HTML off:** `html: false` makes markup text; the allowlist would drop an element anyway.
- **Links:** `md.validateLink` keeps `http:`, `https:` and `mailto:` (`SAFE_LINK`); markdown-it then leaves any other
  link, a relative one included, as the text it was written as. The allowlist checks `href` again and adds
  `target="_blank" rel="noopener noreferrer"`.
- **Images:** the `image` rule writes `<span class="md-image">alt</span>`; no `img` reaches the page. An image whose
  URL fails `validateLink` (`data:`) stays as its Markdown text.
- **No inline style:** markdown-it puts `style="text-align:…"` on aligned table cells; a core rule turns it into the
  class `md-align-left|center|right`. Fenced code drops its `language-…` class.
- **Hidden characters:** text, inline code, code blocks and alt text go through `visibleHtml`: each hidden character
  (`visible.ts`, tab and line feed kept) becomes `<span class="md-hidden">\u{X}</span>`. markdown-it turns a NUL
  into U+FFFD before that (CommonMark), so the preview shows `�` where the editor shows `\u{0}`.
- **Allowlist:** `p ul ol li blockquote pre hr table thead tbody tr th td code em strong s br a span`, headings,
  the classes above, `ol start` and a safe `a href`; nothing else.
- Headings move down two levels (`#` is an `h3` with class `md-h1`), below the screen's `h2` title.

## Layout
`MarkdownView`'s `<style>` reaches the built nodes through `:global` under `.markdown`. Long words wrap
(`overflow-wrap: anywhere`); a table is `display: block` with `overflow-x: auto`, so a wide one scrolls inside
itself; code blocks wrap. No new colour: hidden marks use `--color-hidden-char`.

## Checked
- Tests: `markdown-render.test.ts` (renderer and allowlist, with the stub's samples) and `markdown-preview.test.ts`
  (the switch on the fragment screen). How the samples reach a screen: `checks/stub-and-tests.md`.
- In Chrome against `ctxm serve` (TSK-071, `checks/browser-check.md`): a library with the two samples and a shell
  script, light and dark at 1280 and 400 px: the switch by Tab, Enter and Space, no sideways scroll, nothing ran,
  no CSP violation besides the control.

## Gotchas
- **Enter in a DevTools key event** needs `text: "\r"`, or the focused button is not pressed.
- **happy-dom's `DOMParser`** tries to load an `<iframe>` in a parsed document (a browser's does not); test the
  allowlist with other elements to keep the log clean.
