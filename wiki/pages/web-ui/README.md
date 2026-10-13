---
covers: [web/**]
reviewed: 2026-10-13
---
# Web UI

Svelte 5 with CodeMirror 6 in `web/`, built by the flake's Node toolchain into `web/dist/` for the local server to
serve (ADR-002). It talks only to the local server's API: `docs/api/openapi.yaml`, with the prose in
`docs/api/README.md`. Commands, build output and the manual check: `docs/web-ui.md`.

| Item | What it covers |
|---|---|
| `structure.md` | The `web/` layout, the screens, the contract stub and how the UI is tested |
| `browser-check.md` | Checking the page in headless Chrome against `ctxm serve`: a conflicted project, CSP violations |

Toolchain and npm conventions: `../development/web-toolchain.md`.

## Release 0.1 scope (REQ-001 section 4)
Browse, compose, preview (the flattened template), status and diff, merge and resolve. TSK-019 built the library
side (`getLibrary`, `listTemplates`, `getTemplate`, `getFragment`, `previewTemplate`, `composeTemplate`), TSK-020 the
project side (`listProjects`, `getProjectStatus`, `getLocalDiff`, `getIncoming`, `getConflict`, `planResolution`,
`resolveConflict`).

- A conflict resolved in the UI must show as resolved in the CLI (REQ-001 section 6).
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.
- **Rule (ADR-008):** uploads carry only managed files; a denylist (`.env`, `*.key`, ...) and secret detection block
  them.
- Apply, update, unapply and `update --all` are CLI-only in 0.1 (`../server/api-contract.md`). An update is shown
  read-only (`getIncoming`), with the command `ctxm update --yes <planId>` that applies exactly what was shown.

## What the contract asks of the UI
- **Text:** display a `Label`'s `shown`, send its `raw` back; never display `raw`. `Content` goes into the editor
  raw, with control and invisible characters made visible (as the CLI writes them `\u{X}`; Zs spaces, variation
  selectors and the Hangul filler are valid in names, TSK-010 review), never rendered as HTML. `DiffLine`s and error
  `message`s are already escaped: show them as they are. In `web/`: `Shown.svelte` (with `white-space: pre`, so
  spaces stay visible), `CodeView.svelte`, `MergeEditor.svelte`, `DiffLines.svelte`, `ErrorBox.svelte`.
- **Token:** read `#token=` from the address once, keep it in `sessionStorage`, send `Authorization: Bearer` on every
  API call (`../server/local-security.md`). In `web/`: `src/lib/session.ts`, `src/lib/api/client.ts`.
- **Resolve:** the merge view edits `current` (with the markers) against `rendered` (the template's side), then
  `planResolution`; show its review (change, `EXECUTABLE`, every mark prominently, the diff) and call
  `resolveConflict` with that `planId` only after the user confirms. A `409 plan-changed` means review again. A
  missing file (`current: null`) written again is `create`, with its own flag and marks.
- **Withheld content:** a denylisted path (`.env`, `*.key`, ...) is listed with `withheld: true` and no content or
  diff lines; say so and point to `ctxm diff`. Its conflict is resolved in the CLI or the user's editor.
- **CSP:** read the nonce from `<meta name="ctxm-csp-nonce">` and give it to CodeMirror (`EditorView.cspNonce`); use
  no inline script and no Svelte transitions (they inject styles without it). CodeMirror and its merge view set
  their inline sizes through the CSSOM (`style.cssText`), which `style-src` does not block: no violation in Chrome
  (TSK-020, `browser-check.md`). The CSP stays as the contract says. The built page holds the placeholder
  `__CTXM_CSP_NONCE__` there for the server to replace; `scripts/build.sh` checks the page (`docs/web-ui.md`).
- **Line endings:** an editor whose text is sent back as content follows the core's rule
  (`../core/formats/text-and-whole-file.md`): untouched lines keep their ending; every other line break (typed,
  pasted, dropped, or taken from the template's side by the merge view's arrow) is the file's style, the one of its
  first line break; a lone `\r` is a character. The core's markers end in `\n` also in a CRLF file
  (`../core/formats/conflict-markers.md`). `src/lib/line-endings.ts` says why CodeMirror alone cannot (TSK-020
  review).

See `../server/README.md`, `../security/README.md`.
