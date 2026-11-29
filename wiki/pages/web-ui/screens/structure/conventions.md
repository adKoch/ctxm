---
covers: [web/src/**, web/stub/**, web/tests/**]
reviewed: 2026-11-20
---
# Conventions of `web/`

How a screen of the web UI loads, shows text, asks before a write and takes its look; the layout of `web/`:
`../README.md`.

- A screen loads with `{#await}` on a `$derived` call of the client; errors go to `ErrorBox` (`role="alert"`).
- `Card`, `ErrorBox` and `DiffLines` render block elements: never place one inside a `<p>` (the DOM is built anyway,
  no check warns, the HTML is invalid).
- The client takes raw strings (a Label's `raw`); screens never build URLs.
- The type files are kept in step with `docs/api/openapi.yaml` by hand. A field the contract adds needs a type change
  and, when the stub serves it, nothing else: the stub reads the examples from the contract.
- Writes ask first: compose shows what will be stored and sends `composeTemplate` only on the user's confirmation;
  a resolution sends `resolveConflict` only for a review `planResolution` returned, with the request it reviewed.
  A refusal keeps the review open with the server's word; after a refused confirmation only *Review again* is offered.
  The template editor and a description store on *Save* alone: the editor shows code marks from a check before it
  (`../../template-editor/README.md`).
- `DiffLine`s render one element per line as text (`DiffLines`); code-running marks always go through `CodeMarks`.
- Colours, sizes and spacing come from the tokens, buttons, cards, badges and screen headers from `src/lib/ui/`
  (`../look/README.md`); a component sets no literal colour.
- Text a user typed is shown back through `typedText` (hidden characters as `\u{X}`), since it has no `shown` form.

The contract stub and how the UI is tested: `../../checks/stub-and-tests.md`.
