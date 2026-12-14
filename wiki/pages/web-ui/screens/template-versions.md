---
covers: [web/src/views/TemplateScreen.svelte, web/src/lib/template-page/**, web/src/lib/versions/VersionSelector.svelte, web/src/lib/versions/ReleasedVersion.svelte, web/src/lib/routes.ts, web/src/lib/routes-lookup.ts, web/src/lib/navigation.ts, web/src/lib/versions/selector-focus.ts, web/tests/template-versions.test.ts, web/tests/version-selector-follows.test.ts, web/tests/client-versions.test.ts, web/tests/version-grammar.test.ts, web/stub/parameters.ts]
reviewed: 2026-12-14
---
# A template's page at a version (behaviour `choose-template-version`, REQ-010 §2.7, A1.2)

A template's page has a **Version** selector: the first choice, `Latest`, is the template as the library holds it now;
then every release, as `listTemplateVersions` orders them (the latest first,
`../../server/template-versions/README.md`). The API side is in `../../server/template-versions/`.

- **Address.** The latest is `#/template/<name>`, an earlier version `#/template/<name>/version/<version>` (`routes.ts`:
  `templateAddress`, `templateRoute`). `screenOf` (`routes-lookup.ts`) keeps the version on the screen; the version is
  raw text from the address and goes to the server, which refuses a malformed or unknown one (`400 invalid-version`,
  `404 version-not-found`): the page shows the server's words in its error box, no badge, and keeps the selector, whose
  chosen option then reads "Version not found" (any version the releases do not hold), never a blank. Choosing a version
  opens a new history entry, so Back returns to the one before.
- **The selector follows the page.** On a change the field shows the page's version again at once
  (`VersionSelector.svelte`, `pick`): its `value` follows `selected`, which a move the user stays from (Stay on the
  leave question) leaves as it was (T-5 D2).
- **Focus (web-ui rule 11; T-5 D3).** Each version mounts a new screen, so the control that opened it goes. After the
  selector or "Show the latest" (`openVersionFocusingSelector`) the new selector takes the focus once shown, unless the
  user moved it meanwhile. `selector-focus.ts` holds the request: set by `open`'s `then` (only once the version opens,
  before the next screen is built, as `ScreenContext.open` states), forgotten at the next template screen's mount. Back,
  Forward and links still drop the focus to the page; where the focus goes after a screen change is not decided (rule
  11: "every control is reachable and usable from the keyboard").
- **Read-only.** Once the server answered the template at a version, the page says so apart from the selector
  (`ReleasedVersion.svelte`, from `Template.version`): the badge "Released version, read-only" (true of every release,
  the newest too; colour is never the only sign), "Version <v>" and a "Show the latest" link, so a loading or failed
  versions list still says it. It offers no write: no Edit on the description, no Edit template, no Preview flattened
  (the preview screen shows the library now, though `previewTemplate` takes a version since 5A). "Compose a template"
  stays: it writes a new template, no part of this one. Its fragments are shown as text, not links: `getFragment` reads
  the library as it is now, so a link from an earlier version would show today's content as that version's (the server
  refuses a `version` on it).
- **Editor.** The editor's address (`#/template/<name>/edit`) is always the latest; the server's editing read refuses
  `version=`.
- **Parts.** `VersionSelector.svelte` is a labelled native `select` (keyboard, visible focus from the shared control
  styles, phone width by wrapping), shown as text only; `TemplateScreen.svelte` reads the template at the version and
  lists the versions; `template-page/TemplateEntries.svelte` is its Entries card; `template-page/TemplatePresets.svelte`
  shows available presets (`views/preview-presets.md`).
- **Tests.** `template-versions.test.ts` (selector by its label, read-only state, fragments as text, address, reload,
  Back, a failed versions list, an unknown and a malformed version, never-released template, Compose),
  `version-selector-follows.test.ts` (the selector after Stay and after Leave without saving; the focus after a change
  and after "Show the latest", left where the user moved it, not taken by a page opened later),
  `client-versions.test.ts` (client and stub refusals, a missing `name`), `version-grammar.test.ts` (the contract's
  pattern over the list `tests/shared/version-grammar.json`, which the server test runs `Version::parse` over). Real
  browser: the `template-versions` driver (`../checks/browser-drivers/driving.md`).
