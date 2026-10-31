# Reviewing the Markdown preview's safety (TSK-071, 2026-10-31)

What to check when `web/src/lib/markdown/` changes, so the next review is quicker:
- markdown-it calls `validateLink` on the **normalized** URL (entities decoded, `normalizeLink` applied) for both
  `[text](url)` and `<autolink>`; an email autolink reaches it as `mailto:…`. So an entity-encoded `javascript:`
  is still caught.
- With `html: false` no `html_block` / `html_inline` token exists; raw markup arrives as `text` tokens, so the
  `text` rule override is where hidden characters get marked.
- The default preset caps nesting at 100 (`maxNesting`), which bounds the recursion in `sanitize.ts`.
- `linkify-it` is bundled even with `linkify: false` (markdown-it imports it in its constructor); `argparse` is not.
- The second layer (`sanitize.ts`) is the real guarantee: check that new tags or classes added to the allowlist
  cannot carry a URL, a style or an event handler.
