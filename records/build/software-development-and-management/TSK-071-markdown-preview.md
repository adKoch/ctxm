---
id: TSK-071
title: "Web UI: Markdown files shown rendered, with an Original / Preview switch"
status: completed
requirement: REQ-003
release: 0.3
milestone: 1
branch: task/TSK-071-markdown-preview
depends_on: [TSK-068]
scope: [web/src/lib/markdown/**, web/src/views/FragmentScreen.svelte, web/package.json, web/package-lock.json, flake.nix, scripts/notices/**, THIRD-PARTY-NOTICES, web/tests/markdown*.test.ts, web/tests/browse.test.ts, web/stub/examples.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/look.md   # tokens, building blocks, the contrast test
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and the Vitest tests (examples.ts)
  - wiki/pages/web-ui/checks/browser-check.md   # Chrome check, CSP report
  - wiki/pages/development/web-gotchas.md   # Vite and Vitest traps, invisible characters
  - wiki/pages/development/packaging.md   # notices for the renderer
  - wiki/pages/web-ui/screens/shortcuts.md   # shortcuts never fire while typing
  - wiki/pages/web-ui/screens/structure.md   # web/ layout and conventions
  - wiki/pages/server/local-security.md   # the CSP
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/screens-0-2.md   # closest model: FragmentScreen and the other library screens as built
- wiki/pages/web-ui/contract.md   # CSP and hostile-text rules the renderer must keep
- wiki/pages/development/web-toolchain.md   # adding the renderer through the flake, lock review, the ADR-012 Dependency line

## Goal
A whole Markdown file shown read-only (today the fragment viewer) can be switched between its original text and a
rendered preview, rendered safely, through a part that other screens can reuse for descriptions (REQ-003 §2.1–2.2;
ADR-018 §1). The owner chose "every read-only view"; today the fragment viewer is the only whole-file view.

## Acceptance criteria
```gherkin
Scenario: switch between original and preview
  Given a Markdown fragment with headings, nested lists, a code block, a table and links
  When I open it and choose Preview, then Original
  Then Preview shows them rendered and Original shows the text as before, with line numbers and wrapping

Scenario: only Markdown files have the switch
  Given a fragment that is not Markdown
  When I open it
  Then there is no switch and it shows as before

Scenario: hostile Markdown is safe
  Given Markdown with raw HTML, a script tag, javascript: and data: links, an outside image and hidden characters
  When I preview it
  Then no HTML from the file is live, nothing runs, nothing is loaded from outside, the image shows its alt text and there is no CSP violation

Scenario: the switch works by keyboard and at 400 px
  Given the fragment screen
  When I use only the keyboard, or a 400 px window, light and dark
  Then I can switch, the preview reads well and the page has no sideways scroll

Scenario: the checks still hold
  When scripts/check.sh runs
  Then every step passes, including the CSP check, the contrast test and check-notices with the renderer listed
```

## Constraints
- Wiki: `wiki/pages/web-ui/screens/` is at its 10-item limit: add no file directly there; extend an existing page or
  put a new page in a sub-folder, keeping every page under the word limit.
- ADR-018 §1: one vetted renderer, raw HTML off, safe link schemes, no outside images, no inline style or script.
  The renderer is weighed under ADR-012 (`Dependency:` line). REQ-002 §3 otherwise.

## Out of scope
- Diffs and the merge view (stay text). Descriptions (TSK-074). A new screen for project files (not in 0.3).

## Testing notes
- The Vite dev server with the stub: a Markdown fragment, a hostile Markdown fragment, a non-Markdown fragment;
  Chrome light and dark, 1280 and 400 px; the console and the CSP report.

## Release notes
- Markdown files can be shown as a rendered preview.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: stub scope is `web/stub/examples.ts` only; TSK-072 (same wave) owns the stub's contract, library and
  middleware files.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: dispatched to worker (worktree), milestone 1 wave 2 (TSK-068 merged).
- 2026-10-31: submission 44ce9f5 (markdown-it with html off, link allowlist http/https/mailto, images as alt text,
  then an allowlist sanitizer over an inert DOM; MarkdownView (reusable) and MarkdownFile (switch, opens on
  Original); headings shifted two levels; checks pass; Chrome check on `ctxm serve` light/dark 1280/400 px, hostile
  preview inert, no CSP violation; bundle 484 KB). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — the fragment viewer is CodeView with lineWrapping, one line number per real line; Original keeps exactly that
  Wiki: must-read wiki/pages/web-ui/contract.md — CSP: no inline script or style; hidden characters shown as `\u{X}` as the CLI writes them, so the preview marks them the same way
  Wiki: must-read wiki/pages/development/web-toolchain.md — change the lock only with `npm install --package-lock-only` inside nix develop; the flake builds node_modules from the lock, so flake.nix needed no change
  Wiki: read wiki/pages/development/packaging.md, wiki/pages/development/web-gotchas.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md, wiki/pages/web-ui/screens/look.md, wiki/pages/web-ui/screens/structure.md, wiki/pages/server/local-security.md
  Wiki: created wiki/pages/web-ui/markdown.md
  Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/web-ui/screens/screens-0-2.md, wiki/pages/web-ui/screens/structure.md, wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/development/web-toolchain.md
  Wiki: saved ~15 min (browser-check.md and agents/tester/m1-lib.mjs via browser-drivers.md — a ready Chrome/CSP driver)
  Wiki: cost ~3 min (Enter in a DevTools Input.dispatchKeyEvent needs text "\r"; now in markdown.md Gotchas)
  Dependency: markdown-it 14.3.3 — renders Markdown to HTML for the preview (ADR-018 §1 names it as the example) — alternatives: marked (no dependencies, but it has no html-off switch and no link validation, so both would be hand-written), micromark (many small packages), writing our own (not full CommonMark) — runtime transitive: entities 4.5.0 (BSD-2-Clause), linkify-it, mdurl, punycode.js, uc.micro (MIT), argparse 2.0.1 (Python-2.0, a permissive license; used only by markdown-it's command line and not in the bundle; I checked that web/dist does not contain it); 7 packages, no install scripts, all from registry.npmjs.org with integrity hashes; listed in THIRD-PARTY-NOTICES; no native build
  Dependency: @types/markdown-it 14.2.0 (dev) — TypeScript types for svelte-check — markdown-it ships no types — pulls in @types/linkify-it and @types/mdurl (MIT, dev only, not shipped)
  Proposed: records/build/software-development-and-management/proposed/stub-markdown-fragments.md
- 2026-10-31: dispatched to reviewer, review round 1.
- 2026-10-31: review round 1 PASS on 44ce9f5. Non-blocking: (1) the stub does not serve the Markdown samples on the
  dev server (library.ts is TSK-072's) → proposed `stub-markdown-fragments`; the milestone test uses `ctxm serve`
  with a library; (2) NUL shows as U+FFFD in Preview (CommonMark; documented); (3) suggestion: hidden-character tests
  for inline code, fences and alt text. Reviewer's lines:
  Dependency: markdown-it 14.3.3 — accepted — ADR-018 §1 needs a renderer and names markdown-it. It has the two switches the ADR's limits need (`html:false`, `validateLink`). marked lacks both, and our own code would not be full CommonMark. It is long-maintained and MIT. It adds 7 runtime packages: entities BSD-2-Clause; linkify-it, mdurl, punycode.js, uc.micro MIT; argparse Python-2.0, a permissive license, used only by markdown-it's command line and not bundled. None has an install script, all come from registry.npmjs.org with integrity hashes, there is no native build, and all are listed in THIRD-PARTY-NOTICES (check-notices ok). The bundle cost, about 100 KB, is within ADR-018's "a few hundred KB" consequence. Not impactful under ADR-012 §3, since the owner already decided on a vetted renderer in ADR-018.
  Dependency: @types/markdown-it 14.2.0 (dev) — accepted — types only, MIT, not shipped; pulls in @types/linkify-it and @types/mdurl (dev only).
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — the fragment viewer is CodeView with lineWrapping and one line number per real line; I checked that Original still mounts it unchanged (the test checks cm-lineWrapping and cm-lineNumbers)
  Wiki: must-read wiki/pages/web-ui/contract.md — CSP has no inline style or script and hidden characters show as `\u{X}`; I checked that the preview emits classes only and marks hidden characters the same way
  Wiki: must-read wiki/pages/development/web-toolchain.md — new packages go into the lock and the flake builds node_modules from it with integrity hashes; I checked resolved URLs, licenses and that there are no install scripts in the lock diff
  Wiki: read records/design/architecture-management/ADR-018-page-renderer-and-fonts.md, .claude/rules/clean-code.md, wiki/pages/web-ui/markdown.md
  Wiki: saved ~5 min (web-toolchain.md — knowing the lock is the only flake input, so flake.nix needed no check)
  Wiki: cost ~0 min
- 2026-10-31: merged into main.
