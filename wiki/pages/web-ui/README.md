---
covers: [web/**]
reviewed: 2026-12-13
---
# Web UI

Svelte 5 with CodeMirror 6 in `web/`, built by the flake's Node toolchain into `web/dist/` and embedded into the single
binary for `ctxm serve` to serve (ADR-002). It talks only to the local server's REST API (`docs/api/openapi.yaml`,
`docs/api/README.md`). Commands, build output and manual checks: `docs/web-ui.md`.

## How it works, boundaries and gotchas
The UI is a client-side SPA communicating exclusively over authenticated fetch calls (per-session token from the local
server) with no direct filesystem or git access. Screens cover the library list/graph/outline, template viewer and
editor, multi-source composer, draft preview, incoming updates and 3-way conflict resolution.
- **Security and invariants:** strict CSP, sanitized Markdown allowlist (`markdown/README.md`), withheld sensitive
  files never rendered, non-latest template versions strictly read-only, merge editor preserves original line endings,
  and browser checks drive Chromium over a pipe with no TCP listener (`checks/`).
- **Design rationale:** Svelte 5 + CodeMirror 6 keep the embedded bundle lightweight; a contract stub (`web/stub/`)
  lets Vitest test screens fast without starting Rust, while real Chromium drivers verify full-stack journeys.
- **Known gotchas:** `<style>` lines count toward the file-size cap below; compose source reordering has pointer and
  keyboard edge cases (`compose/moving.md`); version switches and "Stay" confirmations must keep the selector synced
  and restore keyboard focus; `web/stub/` must mirror `docs/api/openapi.yaml` and server check order.

| Item | What it covers |
|---|---|
| `client/` | Contract expectations (text, token, resolve, withheld content, CSP, line endings; `README.md`); page safety checks (`security-in-the-page.md`) |
| `screens/` | `web/` layout and conventions, routes, look and theme, API operations, shortcuts |
| `markdown/README.md` | Markdown preview: renderer, allowlist, Original / Preview switch, ADR-018 limits |
| `markdown/description.md` | Template description: rendered view, Edit / Save, first line in library list |
| `template-editor/` | Template editor: New template and Edit, draft payload (variables too), pre-save check |
| `compose/README.md` | Compose: follow per source, description, parts |
| `compose/moving.md` | Compose: ordering sources by handle (pointer and keyboard) and its gotchas |
| `lineage/` | Template inheritance sections on Library cards and template page, sorting, graph/network (d3-force)/outline views |
| `editor/` | Merge view's result editor and line endings |
| `checks/` | Contract stub, unit/component tests, and real-browser checks |

- **Rule (`.claude/rules/clean-code.md` 11):** a file has at most 200 lines, never more than 300; for a `.svelte` file
  the lines of its `<style>` count too. Going over 200 needs a one-line comment in the file saying why (clean-code
  "Exceptions"), which the reviewer checks; split the file first (a component per part, logic in a `.ts` file).

Toolchain and npm conventions: `../development/web/README.md`. See also `../server/README.md`,
`../security/README.md`.
