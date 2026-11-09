---
covers: [web/tests/markdown-render.test.ts, web/tests/markdown-preview.test.ts, web/src/lib/markdown/**]
reviewed: 2026-11-05
---
# Checking the Markdown preview

How the Markdown preview (`../markdown/README.md`) was tested and what to look at when reviewing a change to it.

## Checked
- Tests: `markdown-render.test.ts` (renderer and allowlist, with the stub's samples) and `markdown-preview.test.ts`
  (the switch on the fragment screen). How the samples reach a screen: `stub-and-tests.md`.
- In Chrome against `ctxm serve` (TSK-071, `browser-check.md`): the two samples and a shell script, light and
  dark, 1280 and 400 px; the switch by Tab, Enter and Space; nothing ran, no CSP violation besides the control.
  TSK-080: the reading width, 1900 to 400 px (happy-dom has no layout).
- Reviewing a change here: `validateLink` sees the normalized URL (entities decoded; an email autolink is `mailto:`);
  with `html: false` raw markup is `text` tokens, where the `text` rule marks hidden characters; nesting is capped at
  100. The allowlist is the real guarantee: a new tag or class must not carry a URL, a style or an event handler.

## Gotchas
- **Enter in a DevTools key event** needs `text: "\r"`.
- **happy-dom's `DOMParser`** tries to load an `<iframe>` in a parsed document; test the
  allowlist with other elements to keep the log clean.
