---
id: TSK-019
title: "Web UI: browse, compose and preview templates"
status: working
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
rounds: { review: 0/3, defect: 0/3 }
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
