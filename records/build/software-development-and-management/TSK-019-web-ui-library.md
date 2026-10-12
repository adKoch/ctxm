---
id: TSK-019
title: "Web UI: browse, compose and preview templates"
status: completed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-019-web-ui-library
depends_on: [TSK-017]
scope: [web/** (new), flake.nix and flake.lock (the Node toolchain), scripts/build.sh, scripts/test.sh, scripts/lint.sh, scripts/format.sh and scripts/check.sh (the web steps only), scripts/lib/**, docs/scripts.md, docs/setup.md, docs/web-ui.md (new), wiki/pages/web-ui/**, wiki/pages/development/**]
wiki:
  - wiki/pages/server/local-security.md   # CSP nonce, token, denylisted paths the UI must respect (reviewer must-read)
  - wiki/pages/cli/porcelain.md   # the fixed words the API enums repeat
  - wiki/pages/development/working-in-worktrees.md   # shell limits, temporary files, node_modules in a worktree
  - wiki/pages/development/wiki-pages.md   # the web-ui pages this task rewrites
  - wiki/pages/core/library/flattening.md   # what the flattened preview shows
  - wiki/pages/core/library/joining.md   # link and copy, the two ways composeTemplate joins
  - wiki/pages/testing/tiers.md   # the web checks belong to the minimal tier
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002 decision 2)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/README.md   # what the contract asks of the UI: Label.shown, token, CSP nonce, withheld content
- wiki/pages/server/api-contract.md   # the operations, the text rule, what stays CLI-only
[worker]
- wiki/pages/development/scripts.md   # the scripts whose web steps this task adds
[reviewer]
- wiki/pages/server/local-security.md   # the security rules the built page is checked against

## Goal
A Svelte + CodeMirror web UI, built by the flake's toolchain, lets the user browse the library, preview a template
and compose a new one by link or copy, through the API contract (docs/api/openapi.yaml), with every name and path
shown as the contract's `shown` text (ADR-002, ADR-014 §4, REQ-001 §4.8; TSK-010 review: visible whitespace and
escaped invisible characters).

## Acceptance criteria
```gherkin
Scenario: the web UI builds and is checked like the rest
  Given a fresh checkout
  When `scripts/build.sh` and `scripts/check.sh` run (through the Nix dev shell)
  Then the UI is built from `web/` into static files, its type check, lint and unit tests run as part of the minimal
    tier, and nothing is fetched outside the flake's pinned inputs and the lock files

Scenario: browse and preview
  Given a server answering the contract's library operations (a stub of the contract in the UI's tests)
  When the user opens the UI with its token, lists templates, opens one and previews it
  Then templates, entries, fragments (read-only in CodeMirror) and the flattened preview show, names and paths use
    `shown`, `withheld` fragments say so instead of showing content, and an error response shows its message

Scenario: compose by link or copy
  Given two templates
  When the user composes a new template from them by link (or by copy) and confirms
  Then the UI sends `composeTemplate` with the sources in the chosen order, shows the new template on success, and
    shows the refusal named by the server on failure

Scenario: the page is safe under the contract's security rules
  Given the contract's Security section
  When the built UI is served
  Then it reads its token from the URL fragment and sends it only as the Bearer header, uses no inline scripts,
    passes the page's style nonce to CodeMirror, makes no request outside `/api/v1` on its own origin, and never
    renders template text as HTML
```

## Constraints
- Svelte + CodeMirror (ADR-002); npm dependencies per ADR-012 (the reviewer decides, impactful ones go to the owner);
  a lock file pins them and the flake builds without network access beyond its inputs.
- The UI is a client of the contract only; it never reaches the file system or the library directly.
- How the server embeds and serves the built files is TSK-018's; this task produces them and says where.

## Out of scope
- Projects, status, diff and resolution (TSK-020); the server (TSK-018).

## Testing notes
Unit and component tests against a stub of the contract's responses (its examples); a manual check in a browser
against the stub; hostile names (RLO, ZWSP, NBSP) shown escaped.

## Release notes
A local web UI to browse, preview and compose templates.

## Log
- 2026-10-12: created by the Leader (outline), written in full after TSK-017 merged. Milestone 4, wave 2, in parallel
  with TSK-046.
- 2026-10-12: librarian batch set `wiki:` and Must read. Dispatched to worker (worktree), milestone 4 wave 2.
- 2026-10-12: submission c2f691d on task/TSK-019-web-ui-library (Svelte 5 + CodeMirror 6 + Vite 8; node_modules
  from the npm lock through Nix `importNpmLock`; Biome for lint/format; stub server from the contract's examples;
  built index.html carries a `__CTXM_CSP_NONCE__` placeholder for TSK-018). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/README.md — show only Label.shown and send raw back; token from #token= into sessionStorage and the Bearer header; nonce from meta ctxm-csp-nonce into EditorView.cspNonce; withheld content is announced and points to ctxm diff
  Wiki: must-read wiki/pages/server/api-contract.md — Label/Content/DiffLine text rule; error messages are already escaped and shown as they are; compose by link via compose_link (TSK-046/TSK-018)
  Wiki: must-read wiki/pages/development/scripts.md — scripts re-enter nix develop, logs go to .cache/, check.sh is the minimal tier (web steps added to build/lint/test/format)
  Wiki: read wiki/pages/server/local-security.md, wiki/pages/development/working-in-worktrees.md, wiki/pages/development/wiki-pages.md, wiki/guidelines.md, docs/api/README.md, docs/api/openapi.yaml
  Wiki: created wiki/pages/development/web-toolchain.md (Node and npm through the flake, npm conventions, gotchas), wiki/pages/web-ui/structure.md (web/ layout, screens, stub, testing)
  Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/development/README.md, wiki/pages/development/scripts.md, wiki/pages/development/working-in-worktrees.md
  Wiki: missing testing/tiers.md does not mention the web checks in the minimal tier (outside my scope; the web steps are described in development/scripts.md and docs/web-ui.md)
  Wiki: cost ~15 min (no page on the Node toolchain in a Nix flake: importNpmLock, Vite's read-only node_modules, import.meta.url rewriting, Svelte's browser condition in Vitest; all now in development/web-toolchain.md)
  Dependency: npm runtime — svelte ^5.57.2, @codemirror/state ^6.7.6, @codemirror/view ^6.43.14 — the UI framework and editor ADR-002 names; only these ship in the bundle (25 runtime packages in the lock, all MIT/ISC/BSD/Apache) — alternatives: the codemirror meta-package and basic-setup (more packages, not needed for read-only views) — no native code, bundle 269 KB minified JS
  Dependency: npm dev tools — vite ^8.3.4, @sveltejs/vite-plugin-svelte ^7.3.1, typescript ^6.0.3, svelte-check ^4.7.6, vitest ^5.0.4, happy-dom ^21.0.1, yaml ^2.9.1, @types/node ^24.19.2 — build, type check, tests (happy-dom chosen over jsdom, which has about 40 more packages; yaml lets the stub read the contract's examples instead of copies) — lock total 102 packages (77 dev, 27 of them optional per-platform binaries); licenses MIT 81, MPL-2.0 12 (lightningcss and its platform binaries, a build-time CSS tool pulled in by Vite 8, not shipped), Apache-2.0 5, ISC 2, BSD 2; prebuilt native binaries (rolldown, lightningcss) are installed through Nix; a large tree per ADR-012 decision 3 (reviewer may mark owner)
  Dependency: flake — pkgs.nodejs (24.21) and pkgs.biome (2.4.15) from the pinned nixpkgs — Node toolchain (ADR-002) and lint/format without an npm ESLint/Prettier tree — alternatives: ESLint plus eslint-plugin-svelte, typescript-eslint and Prettier (well over 100 more npm packages) — no new flake input
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: `link_web_node_modules` in scripts/lib/web.sh and
  `#request` in web/src/lib/api/client.ts over the function-length rule; non-blocking: docs use unpinned Node for lock
  edits; CodeMirror style attributes under the CSP (browser check at the milestone); tiers.md lacks the web checks).
  Reviewer's lines:
  Dependency: npm runtime (svelte ^5.57.2, @codemirror/state ^6.7.6, @codemirror/view ^6.43.14) — accepted — ADR-002 names them; 25 non-dev packages in the lock (all MIT except aria-query/axobject-query Apache-2.0), under the ~30 threshold; no native code; bundle 269 KB JS + 1 KB CSS; the codemirror meta-package and basic-setup would add more packages and are not needed for read-only views.
  Dependency: npm dev tools (vite ^8.3.4, @sveltejs/vite-plugin-svelte ^7.3.1, typescript ^6.0.3, svelte-check ^4.7.6, vitest ^5.0.4, happy-dom ^21.0.1, yaml ^2.9.1, @types/node ^24.19.2) — owner — ADR-012 decision 3 applies on three counts: a large tree (77 dev packages, 27 of them optional per-platform binaries); MPL-2.0 for lightningcss and its 11 platform binaries (weak, file-level copyleft; build-time only, not shipped, used unmodified, so no duty to share source); prebuilt native binaries (rolldown, lightningcss) taken from npm rather than built from source. In its favour: all from registry.npmjs.org with integrity hashes, fetched only by Nix, npm never runs online, nothing reaches the bundle, and the choices are already lean (happy-dom over jsdom, ~40 fewer packages; Biome over ESLint+Prettier, 100+ fewer). Reviewer recommendation: accept.
  Dependency: flake pkgs.nodejs (24.21) and pkgs.biome (2.4.15) from the pinned nixpkgs — accepted — Node is the toolchain ADR-002 planned ("Node arrives with the first web UI task"); Biome is one permissively licensed binary from the existing nixpkgs input, with no new flake input, and replaces an npm ESLint/Prettier tree. Cost: entering the dev shell now also builds the web node_modules (~100 tarballs on first entry, cached after), even for Rust-only work.
  Wiki: must-read wiki/pages/web-ui/README.md — the UI shows only Label.shown, sends raw back, reads the nonce from meta ctxm-csp-nonce into EditorView.cspNonce, and uses no Svelte transitions; checked in Shown.svelte, CodeView.svelte, session.ts and the views.
  Wiki: must-read wiki/pages/server/api-contract.md — error messages are already escaped and shown as they are; compose by link goes through composeTemplate (compose_link, TSK-046); checked ErrorBox.svelte and ComposeScreen.svelte.
  Wiki: must-read wiki/pages/server/local-security.md — the CSP is `default-src 'self'; style-src 'self' 'nonce-<n>'`, the token comes from #token= into sessionStorage and the Bearer header, there are no cookies, and Origin must be the server's; checked against client.ts (credentials omit, redirect error, same origin only), session.ts and the built dist.
  Wiki: read records/design/architecture-management/ADR-012-dependency-decisions.md, ADR-002, .claude/rules/clean-code.md, docs/web-ui.md, docs/api/openapi.yaml, wiki/pages/development/web-toolchain.md (new)
  Wiki: missing testing/tiers.md has no web checks in the minimal tier (as the worker reported)
  Wiki: saved ~10 min (server/local-security.md: the exact CSP and token rules to check the built page against)
- 2026-10-12: back to the worker, review round 2/3. The npm dev-tools dependency goes to the owner before merging
  (ADR-012 decision 3).
- 2026-10-12: owner decision on the npm dev-tools dependency (ADR-012 decision 3): "Accept (Recommended)" — the set
  stays as submitted.
- 2026-10-12: round 2 submission 248aa14 (long functions split; lock edits documented with the pinned toolchain).
  Worker's lines:
  Wiki: must-read wiki/pages/web-ui/README.md — Label.shown only, token from #token= into the Bearer header, nonce into EditorView.cspNonce, withheld content points to ctxm diff
  Wiki: must-read wiki/pages/server/api-contract.md — error messages are already escaped and shown as they are (the client's `refusal` passes them through unchanged)
  Wiki: must-read wiki/pages/development/scripts.md — the web steps live in scripts/lib/web.sh; check.sh is the minimal tier
  Wiki: updated wiki/pages/development/scripts.md (added that .claude/rules/clean-code.md applies to shell functions and the web UI's TypeScript: at most 20 lines, one function per commented section, error handling kept apart; this points to the existing owner rule and adds no new rule line)
  Wiki: missing testing/tiers.md does not mention the web checks (outside my scope; for the librarian, as the review notes)
  Wiki: saved ~0 min | cost ~0 min (fixes were local; no lookup needed)
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-12: review round 2: PASS (round-1 notes 4 and 5 stay open: CodeMirror style attributes under the CSP for
  the milestone browser check and TSK-018; tiers.md for the librarian). Reviewer's lines:
  Dependency: npm runtime (svelte ^5.57.2, @codemirror/state ^6.7.6, @codemirror/view ^6.43.14) — accepted — round 1's trade-off is unchanged: named by ADR-002, 25 permissively licensed packages, no native code, 269 KB JS.
  Dependency: npm dev tools (vite, @sveltejs/vite-plugin-svelte, typescript, svelte-check, vitest, happy-dom, yaml, @types/node) — accepted (owner decision 2026-10-12, ADR-012 decision 3: "Accept (Recommended)") — the set is unchanged since round 1.
  Dependency: flake pkgs.nodejs and pkgs.biome from the pinned nixpkgs — accepted — round 1's trade-off is unchanged.
  Wiki: must-read wiki/pages/web-ui/README.md — the UI shows only Label.shown and sends the token only as the Bearer header; checked that `#init` still builds the only Authorization header.
  Wiki: must-read wiki/pages/server/api-contract.md — error messages are already escaped and shown as they are; `refusal` passes `parsed.message` through unchanged.
  Wiki: must-read wiki/pages/server/local-security.md — no cookies and no redirect elsewhere; `#init` keeps credentials omit and redirect error.
  Wiki: read wiki/guidelines.md (rule lines change only with owner approval; the new scripts.md bullet only restates the existing owner rule), .claude/rules/clean-code.md
  Wiki: saved ~5 min (server/local-security.md, re-used from round 1)
