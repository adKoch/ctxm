---
covers: [web/**]
reviewed: 2026-10-12
---
# Web UI

Svelte with CodeMirror (its merge view for conflicts), built by the flake's Node toolchain and served by the local
server; planned (ADR-002). It talks only to the local server's API: `docs/api/openapi.yaml`, with the prose in
`docs/api/README.md` (TSK-017). Node arrives with the first web UI task (ADR-002); the `web/` layout is that task's.

## Release 0.1 scope (REQ-001 section 4)
Browse, compose, preview (the flattened template), status and diff, merge and resolve. TSK-019 builds the library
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
  `message`s are already escaped: show them as they are.
- **Token:** read `#token=` from the address once, keep it in `sessionStorage`, send `Authorization: Bearer` on every
  API call (`../server/local-security.md`).
- **Resolve:** the merge view edits `current` (with the markers) against `rendered` (the template's side), then
  `planResolution`; show its review (change, `EXECUTABLE`, every mark prominently, the diff) and call
  `resolveConflict` with that `planId` only after the user confirms. A `409 plan-changed` means review again. A
  missing file (`current: null`) written again is `create`, with its own flag and marks.
- **Withheld content:** a denylisted path (`.env`, `*.key`, ...) is listed with `withheld: true` and no content or
  diff lines; say so and point to `ctxm diff`. Its conflict is resolved in the CLI or the user's editor.
- **CSP:** read the nonce from `<meta name="ctxm-csp-nonce">` and give it to CodeMirror (`EditorView.cspNonce`); use
  no inline script and no Svelte transitions (they inject styles without it).

See `../server/README.md`, `../security/README.md`.
