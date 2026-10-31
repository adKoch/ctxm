---
id: TSK-068
title: "Web UI: Geist and Geist Mono, bundled and served by ctxm"
status: completed
requirement: REQ-003
release: 0.3
milestone: 1
branch: task/TSK-068-geist-fonts
depends_on: []
scope: [web/src/lib/ui/tokens.css, web/src/lib/Shown.svelte, web/src/lib/ui/fonts/**, web/src/main.ts, web/vite.config.ts, web/package.json, web/package-lock.json, flake.nix, scripts/notices/**, scripts/check-notices.sh, THIRD-PARTY-NOTICES, docs/web-ui.md, docs/packaging.md, web/tests/ui*.test.ts, wiki/pages/web-ui/**, wiki/pages/development/**]
wiki:
  - wiki/pages/server/local-security.md   # the CSP and nonce that must stay unchanged
  - wiki/pages/development/web-gotchas.md   # Vite and Vitest traps, read-only store
  - wiki/pages/development/packaging-gotchas.md   # stale notices, host tools, clean-system run
  - wiki/pages/web-ui/checks/browser-check.md   # looking at the page in Chrome, light and dark, 400 px
  - wiki/pages/web-ui/contract.md   # CSP and hostile-text rules for the UI
  - wiki/pages/server/local-server.md   # how the server serves the embedded web/dist
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/look.md   # tokens.css, system fonts today, the contrast test, ui tests
- wiki/pages/development/packaging.md   # notices: how THIRD-PARTY-NOTICES is made and checked (add Geist, SIL OFL 1.1)
- wiki/pages/development/web-toolchain.md   # adding npm packages through the flake, lock review, ADR-012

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
- Wiki: `wiki/pages/web-ui/screens/` is at its 10-item limit: add no file directly there; extend an existing page or
  put a new page in a sub-folder, keeping every page under the word limit.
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
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: dispatched to worker (worktree), milestone 1 wave 1.
- 2026-10-31: interrupted by the usage limit, resumed. Then worker Exception (input-required) on commit ddd52a1: the
  scenario's "paths in Geist Mono" needs `web/src/lib/Shown.svelte` (own `font-family: ui-monospace`), outside scope.
  Leader: option 1, `web/src/lib/Shown.svelte` added to scope (no wave-1 task touches it). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — a family token goes in tokens.css; CodeMirror's classes are outranked with `#app`, not !important (I used this for the editor font)
  Wiki: must-read wiki/pages/development/packaging.md — npm license files come in through CTXM_WEB_NODE_MODULES, so a runtime npm package gets its notice without a render.mjs change
  Wiki: must-read wiki/pages/development/web-toolchain.md — change the lock with `npm install --package-lock-only` through the flake and re-enter the shell
  Wiki: also used wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md (agents/tester/m1-lib.mjs as a model for the driver)
  Wiki: updated wiki/pages/web-ui/screens/look.md, wiki/pages/development/web-toolchain.md, wiki/pages/development/web-gotchas.md (Vite fs.allow and Nix store links), wiki/pages/development/packaging.md
  Wiki: saved ~10 min (browser-check.md) | cost ~10 min (why the dev server's font URLs answered 403)
  Dependency: @fontsource-variable/geist 5.3.0 and @fontsource-variable/geist-mono 5.3.0 — Geist and Geist Mono as Latin variable woff2 files (ADR-018) — considered: copying the woff2 files from vercel/geist-font into web/src/lib/ui/fonts/ (no integrity pin, and a hand-kept notice in scripts/notices/), or Vercel's `geist` npm package (built for Next.js, ships whole fonts) — no transitive dependencies, no install scripts, OFL-1.1 with a LICENSE file, resolved from registry.npmjs.org with sha512 integrity; only the two Latin upright files reach dist (52,528 bytes); the build gains two Nix fetches.
- 2026-10-31: submission 3dadb4e on ddd52a1 (fonts bundled via @fontsource-variable packages, fonts.css, tokens,
  Shown.svelte to `--font-mono`, vite fs.allow for the dev server, notices; checks pass; binary +53,248 bytes;
  headless Chrome light/dark 1280/400 px, own-origin fonts only, no CSP violation, fallback readable). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/look.md — a family token goes in tokens.css; CodeMirror's generated classes are outranked with `#app`, not !important (I used this for the editor font)
  Wiki: must-read wiki/pages/development/packaging.md — npm license files come in through CTXM_WEB_NODE_MODULES, so a runtime npm package gets its notice without a render.mjs change
  Wiki: must-read wiki/pages/development/web-toolchain.md — change the lock with `npm install --package-lock-only` through the flake and re-enter the shell
  Wiki: also used wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md (agents/tester/m1-lib.mjs as a model for the driver), wiki/pages/development/web-gotchas.md
  Wiki: updated wiki/pages/web-ui/screens/look.md (fonts section, fonts.css row, tokens), wiki/pages/development/web-toolchain.md (the new packages), wiki/pages/development/web-gotchas.md (Vite fs.allow and Nix store links), wiki/pages/development/packaging.md (font notices)
  Wiki: saved ~10 min (browser-check.md) | cost ~10 min (why the dev server's font URLs answered 403)
  Dependency: @fontsource-variable/geist 5.3.0 and @fontsource-variable/geist-mono 5.3.0 — Geist and Geist Mono as Latin variable woff2 files (ADR-018) — considered: copying the woff2 files from vercel/geist-font into web/src/lib/ui/fonts/ (no integrity pin, and a hand-kept notice in scripts/notices/), or Vercel's `geist` npm package (built for Next.js, ships whole fonts) — no transitive dependencies, no install scripts, OFL-1.1 with a LICENSE file, resolved from registry.npmjs.org with sha512 integrity; only the two Latin upright files reach dist (52,528 bytes); the build gains two Nix fetches.
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on 3dadb4e. Suggestion: vite.config.ts realpathSync fails with a bare ENOENT if
  node_modules is not linked (scripts always link it); nitpick: Geist copyright line copied as-is from upstream.
  Reviewer's lines:
  Dependency: @fontsource-variable/geist 5.3.0 and @fontsource-variable/geist-mono 5.3.0 — accepted — Needed for ADR-018 (the owner chose Geist). They are font files only, with no dependencies and no install scripts. License is OFL-1.1 with a LICENSE file. Both are pinned by sha512 integrity from registry.npmjs.org. Fontsource is widely used and maintained. Only 52,528 bytes reach dist, and the binary grows by +53 KB. Copying the files from vercel/geist-font would mean no integrity pin and a hand-kept notice. Not an owner case: no runtime code, and the font choice is already the owner's (ADR-018).
  Wiki: must-read wiki/pages/web-ui/screens/look.md — family tokens go in tokens.css and CodeMirror's generated classes are outranked with `#app`; I checked fonts.css against this
  Wiki: must-read wiki/pages/development/packaging.md — npm license files come in through the npm path in render.mjs, so no script change is needed for the Geist notices; confirmed by check-notices passing
  Wiki: must-read wiki/pages/development/web-toolchain.md — new npm packages come in through the lock with integrity (one Nix fetch per lock entry) and are weighed under ADR-012; I checked the two lock entries against this
  Wiki: read wiki/pages/server/local-security.md (CSP), wiki/pages/development/web-gotchas.md
  Wiki: saved ~5 min (look.md)
- 2026-10-31: merged into main.
