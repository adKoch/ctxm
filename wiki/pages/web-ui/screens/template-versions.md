---
covers: [web/src/views/TemplateScreen.svelte, web/src/lib/versions/VersionSelector.svelte, web/src/lib/routes.ts, web/src/lib/navigation.ts, web/tests/template-versions.test.ts, web/tests/client-versions.test.ts, web/tests/version-grammar.test.ts, web/stub/parameters.ts]
reviewed: 2026-11-28
---
# A template's page at a version (behaviour `choose-template-version`, REQ-010 §2.7, A1.2)

A template's page has a **Version** selector: the first choice, `Latest`, is the template as the library holds it now; then every release, as `listTemplateVersions` orders them (the latest first, `../../server/template-versions/README.md`). The API side is in `../../server/template-versions/`.

- **Address.** The latest is `#/template/<name>`, an earlier version `#/template/<name>/version/<version>` (`routes.ts`: `templateAddress`, `templateRoute`). `screenOf` keeps the version on the screen; the version is raw text from the address and goes to the server, which refuses a malformed or unknown one (`400 invalid-version`, `404 version-not-found`): the page shows the server's words in its error box and keeps the selector. Choosing a version opens a new history entry, so Back returns to the one before.
- **Read-only.** An earlier version shows the word badge "Earlier version, read-only" (colour is never the only sign) and offers no write: no Edit on the description, no Edit template, no Preview flattened (that preview is of the library now). Its fragments are shown as text, not links: `getFragment` reads the library as it is now, so a link from an earlier version would show today's content as that version's (the server refuses a `version` on it).
- **Editor.** The editor's address (`#/template/<name>/edit`) is always the latest; the server's editing read refuses `version=`.
- **Parts.** `VersionSelector.svelte` is a labelled native `select` (keyboard, visible focus from the shared control styles, phone width by wrapping), shown as text only; `TemplateScreen.svelte` reads the template at the version and lists the versions.
- **Tests.** `template-versions.test.ts` (selector by its label, read-only state, address, reload, Back, an unknown version, never-released template), `client-versions.test.ts` (client and stub refusals, a missing `name`), `version-grammar.test.ts` (the contract's pattern over the list `tests/shared/version-grammar.json`, which the server test runs `Version::parse` over).
