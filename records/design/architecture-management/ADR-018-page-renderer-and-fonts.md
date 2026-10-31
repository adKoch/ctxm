---
id: ADR-018
title: The page may carry a vetted Markdown renderer and bundled fonts, served by ctxm itself
status: accepted
date: 2026-10-31
deciders: adam koc (owner)
amends: REQ-002 §3 ("No new runtime dependency in the page")
---
## Context
REQ-002 kept the page free of runtime dependencies. REQ-003 needs Markdown shown rendered (§2.1–2.3) and a more
pleasant font (§2.6). The page's CSP is `default-src 'self'` with a style nonce. It allows nothing from outside the
page, so fonts cannot come from a CDN.

## Decision
1. **One Markdown renderer** joins the page as a runtime dependency: an established CommonMark library, for example
   markdown-it. The worker proposes it and the reviewer weighs it under ADR-012. It goes to the owner only if it
   meets ADR-012's "impactful" test.
   - Raw HTML is off.
   - Links are limited to safe schemes; `javascript:`, `data:` and the like are shown as text.
   - Outside images are not loaded; their alt text is shown.
   - The output stays within the CSP: no inline style, no script.
2. **Bundled fonts:** Geist and Geist Mono (SIL OFL 1.1) as Latin-subset woff2 files. They are built into the page and
   served by ctxm from its own origin, so the CSP is unchanged. The system font stack stays as the fallback.
3. **Notices.** The renderer and the fonts appear in `THIRD-PARTY-NOTICES` with their licenses, and `check-notices`
   covers them.

## Consequences
- The binary grows by the renderer and the fonts, a few hundred KB.
- Rendered Markdown is new hostile-content surface. Tests feed it raw HTML, script links, outside images and hidden
  characters.

## Owner's words
- Renderer: "Vetted library (Recommended)" (2026-10-31).
- Font: "can you propose using some more modern or pleasant font?" Then "Geist + Geist Mono" (2026-10-31).
