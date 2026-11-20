---
covers: [web/**]
reviewed: 2026-11-20
---
# Web UI

Svelte 5 with CodeMirror 6 in `web/`, built by the flake's Node toolchain into `web/dist/` for the local server to
serve (ADR-002). It talks only to the local server's API: `docs/api/openapi.yaml`, with the prose in
`docs/api/README.md`. Commands, build output and the manual check: `docs/web-ui.md`.

| Item | What it covers |
|---|---|
| `security-in-the-page.md` | Where the CSP, outside text, the Markdown allowlist and the address rules are described and checked |
| `contract.md` | What the contract asks of the UI (text, token, resolve, withheld content, CSP, line endings); release 0.1 scope |
| `screens/` | The `web/` layout and conventions, addresses, look and theme, API operations; where a screen, the shell or the shortcuts are written down |
| `markdown/README.md` | The Markdown preview: renderer, allowlist, the Original / Preview switch, how ADR-018's limits are met |
| `markdown/description.md` | A template's description: rendered, Edit / Save, its first line in the library list |
| `template-editor/` | The template editor: New template and Edit, what a draft sends (its variables too), the check before the save |
| `compose/README.md` | Compose: follow per source, a description, the parts |
| `compose/moving.md` | Compose: ordering sources by a handle (pointer and keyboard) and its gotchas |
| `lineage/` | What a template inherits from: the sections on Library cards and the template page, sorting, and the Library's graph, network (d3-force) and outline views |
| `editor/` | The merge view's result editor and line endings |
| `checks/` | The contract stub, how the UI is tested, and checks in a real browser |

- **Rule (`.claude/rules/clean-code.md` 11):** a file has at most 200 lines, never more than 300; for a `.svelte` file
  the lines of its `<style>` count too. Going over 200 needs a one-line comment in the file saying why (clean-code
  "Exceptions"), which the reviewer checks; split the file first (a component per part, logic in a `.ts` file).

Toolchain and npm conventions: `../development/web-toolchain.md`. See also `../server/README.md`,
`../security/README.md`.
