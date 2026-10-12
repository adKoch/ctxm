# Reviewing an npm lock (ADR-012)

Learned in the TSK-019 review (2026-10-12).

- Node is not on the host: run lock summaries through the dev shell, `nix develop -c node <script> <abs path>`.
- One pass over `web/package-lock.json` `packages` gives what ADR-012 needs: count, `dev` and `optional` counts,
  `license` tally, `hasInstallScript` entries, the `resolved` hosts (expect only `registry.npmjs.org`) and entries
  without `integrity` (expect none). The non-dev entries are what the bundle can ship.
- CSP of the built page: `web/scripts/check-dist.mjs` runs in `scripts/build.sh`; look at `web/dist/index.html`
  after `scripts/check.sh` for the nonce placeholder and same-origin `/assets/` URLs.
- CodeMirror sets some `style` attributes (tab-size, gutter heights) that `style-src` without `'unsafe-inline'`
  blocks; its style sheets take `EditorView.cspNonce`.
