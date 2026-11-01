---
id: TSK-074
title: "Template screen: the description shown rendered, Edit and Save; first line in the library list"
status: completed
requirement: REQ-003
release: 0.3
milestone: 2
branch: task/TSK-074-template-description
depends_on: [TSK-071, TSK-072]
scope: [web/src/views/TemplateScreen.svelte, web/src/views/LibraryScreen.svelte, web/src/lib/description/**, web/tests/library-look.test.ts, web/tests/description*.test.ts, docs/web-ui.md, wiki/pages/web-ui/**]
wiki:
  - wiki/pages/web-ui/screens/wrapping.md   # long and hostile text wraps
  - wiki/pages/web-ui/screens/look.md   # tokens, building blocks
  - wiki/pages/web-ui/screens/operations.md   # API operations; the new save call
  - wiki/pages/web-ui/editor/line-endings.md   # line endings in editors
  - wiki/pages/web-ui/editor/merge-view.md   # editor setup in CodeMirror
  - wiki/pages/web-ui/checks/browser-check.md   # Chrome check
  - wiki/pages/web-ui/checks/stub-and-tests.md   # the stub and the Vitest tests
  - wiki/pages/core/library/editing-descriptions.md   # what Save stores and refuses (TSK-070)
  - wiki/pages/core/library/template-toml.md   # where the description lives
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (chat, 2026-10-31 — REQ-003 and v0.3 plan "approved")
---
## Must read
[worker, reviewer, tester]
- wiki/pages/web-ui/screens/screens-0-2.md   # closest model: TemplateScreen and LibraryScreen as built
- wiki/pages/web-ui/markdown.md   # the renderer and Preview to reuse for the rendered description (TSK-071)
- wiki/pages/web-ui/editor/README.md   # the CodeMirror editor to reuse for Edit
- wiki/pages/web-ui/screens/shortcuts.md   # shortcuts never fire while typing

## Goal
A template's description is shown rendered as Markdown on its screen; Edit shows the raw text in an editor and Save
stores it; the library list shows its first line (REQ-003 §2.3).

## Acceptance criteria
```gherkin
Scenario: the description is shown rendered
  Given a local template with a Markdown description
  When I open it in the library
  Then the description shows rendered, and the library list shows only its first line

Scenario: edit and save
  Given that template
  When I press Edit, change the text and Save
  Then the editor showed the raw text, the saved text shows rendered, and Cancel would have kept the old text

Scenario: refusals
  Given the library changed since the screen read it, or a subscribed template
  When I save, or look for Edit
  Then a stale save is refused with its reason and my text kept, and a subscribed template offers no Edit

Scenario: hostile descriptions are safe
  Given a description with raw HTML, script links, an outside image and hidden characters
  When it shows, in the list and rendered
  Then nothing is live or loaded and there is no CSP violation

Scenario: narrow, dark, keyboard
  Given 400 px, light and dark, keyboard only
  When I view and edit a description
  Then it works and reads well, shortcuts do not fire while typing, and scripts/check.sh passes
```

## Constraints
- Wiki: `wiki/pages/web-ui/screens/` is at its 10-item limit: add no file directly there; extend an existing page or
  put a new page in a sub-folder, keeping every page under the word limit.
- ADR-018 (the renderer from TSK-071, nothing else); REQ-002 §3.

## Out of scope
- Compose (TSK-073).

## Testing notes
- The Vite dev server with the stub; Chrome, light and dark, 1280 and 400 px; a stale save.

## Release notes
- A template's description shows as Markdown and can be edited in the web UI.

## Log
- 2026-10-31: written by the Leader from REQ-003 and the v0.3 plan (approved by the owner, 2026-10-31: "approved").
  Librarian references before dispatch.
- 2026-10-31: librarian batch 713ef27 set `wiki:` and Must read. Flags: web-ui/screens/ at 10 items (Leader: a Constraints line in TSK-068/071/073/074 says where new pages go); joining.md 534 words (TSK-069 may split it); ComposeScreen near the 200-line limit (TSK-073 splits into lib/compose/**, in scope).
- 2026-10-31: librarian batch 8ffb463 set/rechecked `wiki:` and Must read (no flags).
- 2026-10-31: TSK-071 and TSK-072 merged. Dispatched to worker (worktree), milestone 2 wave 3.
- 2026-10-31: submission 0589975 (DescriptionEditor and EditableDescription in lib/description, reusable by TSK-073;
  description rendered through MarkdownView, Edit/Save/Cancel, readAt follows the last save; library list shows the
  first line as plain text; every template offers Edit (no subscriptions yet); checks pass; Chrome check light/dark
  1280/400 px, stale save refused with text kept, hostile description inert). Not yet sent to review (owner paused
  the session). Worker's lines:
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — a second `{#await}` needs its own catch (header awaits `p.catch(() => null)`); I kept that and put the description in a Card with an h3 header
  Wiki: must-read wiki/pages/web-ui/markdown.md — `MarkdownView` is the read-only preview (replaceChildren, never {@html}) to reuse for descriptions; hidden characters become `md-hidden` \u{X}
  Wiki: must-read wiki/pages/web-ui/editor/README.md — points to line-endings.md: an editor whose text is sent back keeps the text's line endings, so DescriptionEditor uses editableText/fileTextOf
  Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — no shortcut fires for a key whose target is in any `.cm-editor`, so the CodeMirror editor needs nothing extra (checked by test and in Chrome)
  Wiki: also used wiki/pages/web-ui/checks/stub-and-tests.md, wiki/pages/web-ui/checks/browser-check.md, wiki/pages/web-ui/checks/browser-drivers.md, wiki/pages/core/library/editing-descriptions.md, wiki/pages/web-ui/editor/line-endings.md
  Wiki: created wiki/pages/web-ui/description.md (the parts, readAt after a save, why every template offers Edit, the stub's fixed commit, the $derived gotcha, what was checked)
  Wiki: updated wiki/pages/web-ui/README.md, wiki/pages/web-ui/markdown.md, wiki/pages/web-ui/screens/screens-0-2.md
  Wiki: saved ~15 min (checks/browser-drivers.md, whose m1-lib.mjs gave a ready Chrome driver) | cost ~5 min (whether the contract marks subscribed templates; answer only in the v0.3 plan Log)
- 2026-11-01: owner: "continue". Dispatched to reviewer, review round 1.
- 2026-11-01: review round 1 PASS on 0589975 (no {@html}; renderer and allowlist reused; stale save keeps the text;
  shortcuts ignored in the editor). Non-blocking: (1) description headings render as h3, the same level as the
  card's "Description" h3 → Leader filed proposed `description-heading-level`; (2) leaving the screen while editing
  drops the draft silently (UI draft only; relayed to TSK-073, which reuses the component); (3) `"` shown as `\"` in
  the list, unchanged from before. Reviewer note agents/reviewer/web-description-review.md. Reviewer's lines:
  Wiki: must-read wiki/pages/web-ui/screens/screens-0-2.md — names wrap anywhere through `Shown` with `wrap="anywhere"`; the list's first line keeps that, so a long hostile line cannot widen the card
  Wiki: must-read wiki/pages/web-ui/markdown.md — `MarkdownView` fills an article with `replaceChildren`, never `{@html}`; I confirmed the diff adds no `{@html}` and reuses it
  Wiki: must-read wiki/pages/web-ui/editor/README.md — points to line-endings.md for editors whose text is sent back; DescriptionEditor uses `editableText`/`lineBreakOf`/`fileTextOf`
  Wiki: must-read wiki/pages/web-ui/screens/shortcuts.md — no shortcut fires for a key whose target is in any `.cm-editor`; the test dispatches `l` on `.cm-content` and the screen stays
  Wiki: also used wiki/pages/core/library/editing-descriptions.md (the tip must equal `read_at`, otherwise 409 `library-changed`; the same text again writes nothing), wiki/pages/web-ui/screens/operations.md, wiki/guidelines.md (limits)
  Wiki: saved ~5 min (core/library/editing-descriptions.md: the stale rule and the answer to an empty or unchanged save)
- 2026-11-01: merged into main.
