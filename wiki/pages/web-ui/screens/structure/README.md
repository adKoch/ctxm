---
covers: [web/src/**, web/stub/**, web/tests/**, web/scripts/**, web/index.html, web/vite.config.ts]
reviewed: 2026-11-28
---
# Structure of `web/`

Built in TSK-019 (library side) and TSK-020 (project side). One page, no router library: since TSK-054 each screen
(`src/lib/navigation.ts`) has its own address in the fragment, so the browser's history is the trail of screens.
`open` pushes a history entry, `replace` swaps the current one (after a resolution, the status). The addresses:
`../addresses/README.md`.

| Path | What it holds |
|---|---|
| `src/main.ts` | Reads the token and the style nonce, mounts `App` |
| `src/lib/api/` | `types.ts`, `project-types.ts`, `draft-types.ts`, `author-types.ts`, `version-types.ts` and `clash-types.ts` (the contract's schemas, by hand), `client.ts` (the only network access) |
| `src/lib/session.ts` | Token from `#token=` and `sessionStorage`; nonce from the meta element |
| `src/lib/navigation.ts`, `routes.ts`, `routes-lookup.ts`, `routes-history.ts` | The screens; their addresses; their lookup; what a history entry keeps |
| `src/lib/visible.ts`, `editor.ts`, `line-endings.ts`, `inserted-lines.ts` | Hidden set (`\u{X}`); shared editor extensions; kept line endings; multi-line inserted text (`../../editor/merge-view.md`) |
| `src/lib/*.svelte` | `Shown`, `CodeView` (read-only), `MergeEditor`, `DiffLines`, `CodeMarks`, `WithheldNote`, `ResolutionReviewPanel`, `ErrorBox` |
| `src/lib/markdown/` | The Markdown preview and its Original / Preview switch (`../../markdown/README.md`) |
| `src/lib/template-editor/` | The template editor's draft, check and form (`../../template-editor/README.md`) |
| `src/lib/lineage/` | What a template inherits from: the kinds' look and the list (`../../lineage/README.md`) |
| `src/lib/draft/` | A file's writers in words, the draft screen's parts, the review notes and the clash warning the incoming screen shares (`../views/draft.md`) |
| `src/lib/shell/` | The frame every screen sits in: sidebar and breadcrumb (`../shell.md`) |
| `src/lib/unsaved/` | The question before unsaved changes are dropped (`../addresses/README.md`) |
| `src/lib/ui/` | The look (`../look/README.md`): tokens and both themes, `Button`, `Card`, `Badge`, `StatusBadge`, `PageHeader`, `WarningNote` |
| `src/app.css` | Page-wide base styles on the tokens; imports `src/lib/ui/*.css` |
| `src/views/` | One screen each: library, template, preview, template editor, fragment, compose; projects, project, local diff, incoming, draft, conflict |
| `stub/` | The contract stub: tests and the Vite dev server use it, the build never does (`../../checks/stub-and-tests.md`) |
| `tests/` | Vitest in happy-dom; `helpers.ts` mounts the app against the stub |
| `scripts/check-dist.mjs` | The built page against the CSP |

The conventions every screen follows: `conventions.md`.

## Pages here
| Item | What it covers |
|---|---|
| `conventions.md` | The conventions every screen follows: loading, text, writes that ask first, the look |
