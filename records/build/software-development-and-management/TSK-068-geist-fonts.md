---
id: TSK-068
title: "Web UI: Geist and Geist Mono, bundled and served by ctxm"
status: submitted
requirement: REQ-003
release: 0.3
milestone: 1
branch: task/TSK-068-geist-fonts
depends_on: []
scope: [web/src/lib/ui/tokens.css, web/src/lib/ui/fonts/**, web/src/main.ts, web/vite.config.ts, web/package.json, web/package-lock.json, flake.nix, scripts/notices/**, scripts/check-notices.sh, THIRD-PARTY-NOTICES, docs/web-ui.md, docs/packaging.md, web/tests/ui*.test.ts, wiki/pages/web-ui/**, wiki/pages/development/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read

## Goal
The web UI's text is set in Geist and its code, editors and paths in Geist Mono, on every screen, and the fonts come
from ctxm itself, so the page looks more modern on any system (REQ-003 §1.5, §2.6; ADR-018 §2–3).

## Acceptance criteria
```gherkin
Scenario: the UI uses the new fonts
  Given ctxm serve and the page open in a browser, light and dark
  When I look at any screen
  Then text is set in Geist and code, editors and paths in Geist Mono

Scenario: fonts come from the page's own origin
  Given the page open in a browser
  When it loads
  Then every font request goes to ctxm's own origin, nothing is loaded from outside, and there is no CSP violation

Scenario: a font that fails falls back
  Given a font file that does not load
  When I look at a screen
  Then the text shows in the system fonts and stays readable

Scenario: the fonts are in the notices
  When scripts/check.sh runs
  Then every step passes, including the contrast test and check-notices, and THIRD-PARTY-NOTICES lists Geist and Geist Mono with the SIL OFL 1.1 text
```

## Constraints
- ADR-018: the CSP and its nonce stay as they are; nothing is loaded from outside the page. The fonts are Latin
  subsets in woff2. Any new dependency or flake input is weighed under ADR-012.
- REQ-002 §3 otherwise (400 px, keyboard, hostile names).

## Out of scope
- Markdown rendering (TSK-071). Any other change to colours or layout.

## Testing notes
- The page from `ctxm serve` (packaged build) in Chrome, light and dark, 1280 and 400 px; the network panel shows
  where the fonts come from. The binary size before and after.

## Release notes
- The web UI uses the Geist and Geist Mono fonts.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
