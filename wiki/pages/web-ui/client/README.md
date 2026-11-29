---
covers: [web/**]
reviewed: 2026-10-31
---
# What the web UI must do (the contract and release 0.1)

What the web UI must do in release 0.1, from the requirements, and what stays CLI-only.

## Release 0.1 scope (REQ-001 section 4)
Browse, compose, preview (the flattened template), status and diff, merge and resolve; the operations each side
calls and what stays CLI-only: `../screens/views/operations.md`.

- A conflict resolved in the UI must show as resolved in the CLI (REQ-001 section 6).
- **Rule (ADR-008):** code-running changes are marked prominently in every diff.
- **Rule (ADR-008):** uploads carry only managed files; a denylist (`.env`, `*.key`, ...) and secret detection block
  them.

## What the contract asks of the UI
- **Text:** display a `Label`'s `shown`, send its `raw` back; never display `raw`. `Content` goes into the editor
  raw, with control and invisible characters made visible (as the CLI writes them `\u{X}`; Zs spaces, variation
  selectors and the Hangul filler are valid in names, TSK-010 review), never rendered as HTML. `DiffLine`s and error
  `message`s are already escaped: show them as they are. Components: `../screens/structure/README.md`.
- **Token:** read `#token=` from the address once, keep it in `sessionStorage`, send `Authorization: Bearer` on every
  API call (`../../server/local-security/README.md`). Screen addresses (`#/…`, `../screens/addresses/README.md`) never
  hold it.
- **Resolve:** the merge view edits `current` (with the markers) against `rendered` (the template's side), then
  `planResolution`; show its review (change, `EXECUTABLE`, every mark prominently, the diff) and call
  `resolveConflict` with that `planId` only after the user confirms. A `409 plan-changed` means review again. A
  missing file (`current: null`) written again is `create`, with its own flag and marks.
- **Withheld content:** a denylisted path (`.env`, `*.key`, ...) is listed with `withheld: true` and no content or
  diff lines; say so and point to `ctxm diff`. Its conflict is resolved in the CLI or the user's editor.
- **CSP:** read the nonce from `<meta name="ctxm-csp-nonce">` and give it to CodeMirror (`EditorView.cspNonce`); use
  no inline script and no Svelte transitions (they inject styles without it). CodeMirror and its merge view set
  their inline sizes through the CSSOM, which `style-src` does not block (`../checks/browser-check.md`). The CSP stays
  as the
  contract says. The built page holds the placeholder
  `__CTXM_CSP_NONCE__` there for the server to replace; `scripts/build.sh` checks the page (`docs/web-ui.md`).
- **Line endings:** an editor whose text is sent back as content keeps untouched lines' endings and writes every
  other line break in the file's style: `../editor/line-endings.md`.

See `../../server/README.md`, `../../security/README.md`.

## Pages here
| Item | What it covers |
|---|---|
| `security-in-the-page.md` | Where the CSP, outside text, the Markdown allowlist and the address rules are described and checked |
