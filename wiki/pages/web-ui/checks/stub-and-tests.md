---
covers: [web/stub/**, web/tests/**]
reviewed: 2026-10-31
---
# Testing the web UI and its contract stub

The layout is in `../screens/structure.md`.

## The stub
`stub/examples.ts` reads `docs/api/openapi.yaml` and returns its examples by operation and status, so a changed
example changes the tests. `stub/contract.ts` routes and refuses as the server would (401 without a 64-hex Bearer
token, compose refusals in the core's order, unknown body fields `bad-request`). The library side: `library.ts`
(templates, composed ones, the description save), `stub-templates.ts` (made-up ones, the Markdown samples),
`compose-clash.ts`, `template-names.ts` (the server's name rules). The project side: `project-routes.ts` (routes,
closed bodies), `projects.ts` (the operations in the server's order: registry, denylist, lock, flag),
`project-cases.ts` (the example projects, a hostile one), `resolution.ts` (review, markers, plan identifier, diff
lines). Tests use `stub.projects.editOnDisk` (then `plan-changed`) and `failNextWrite` (a refusal). The template
`markdown` holds the Markdown samples of `examples.ts` (`MARKDOWN_FILE`, `HOSTILE_MARKDOWN`, TSK-071); other file
fragments hold `HOSTILE_CONTENT`. `stubServing` (`markdown-preview.test.ts`) puts a sample into `rust/CLAUDE.md`.
- Compose (TSK-072): a followed source is a `link` item, a copied one's items are copied. A copied and a followed
  source refuse as the core does (`variable-clash`, then `entry-clash` on one fragment and target of their previews).
  Every made-up template holds `hooks/check.sh` for `.claude/hooks/check.sh`, so two always clash.
  `rust` previews as the contract example, so a followed `rust` and copied made-up ones never clash.
- A description save refuses in the server's order (a malformed name, `readAt`, an unknown template) and moves
  the commit (then the old one is `library-changed`); compose does not.
- A read or preview of a `.git` name is `invalid-name` (TSK-078); that rule only, so hostile names stay readable.

## Testing
- Component tests mount `App` and click through it; a button or link is found by its text or `aria-label`
  (`click`). Two controls with one text (the sidebar's "Compose", a confirm button) make it click the wrong one:
  name them apart.
- The address and `history` live as long as the test file in happy-dom: `mountApp` starts a test at `/` with no
  history entry (a new tab); `reloadApp` mounts again in the same tab (a reload, or after `history.replaceState` a
  typed or bookmarked address). `history.back()`/`forward()` fire `popstate`; a `settle()` lets the screen show.
  `goBack()` (`helpers.ts`) does both: the browser's back button, as the UI has none.
- CodeMirror runs in happy-dom: `.cm-content`, `.cm-ctxm-hidden` and its `<style nonce>` elements can be asserted.
  style-mod mounts one `<style>` per document for the whole test file; an editor mounted without a nonce leaves the
  attribute an earlier one set. CodeMirror's `img.cm-widgetBuffer` is in every editor: assert on `script` or
  `[onerror]`, not `img`, for markup that must not render.
- The merge view also runs in happy-dom: `EditorView.findFromDOM(root.querySelector(".cm-merge-a"))` gives the
  result's editor, and a `dispatch` of changes edits it as typing would. `undo`/`redo` from `@codemirror/commands`
  take the view. A key for CodeMirror's keymap is a `keydown` on `.cm-content`; with Shift it needs `keyCode` too
  (`{ key: "Z", keyCode: 90, ctrlKey: true, shiftKey: true }`), or the binding is not found. A `beforeinput`
  `InputEvent` reaches the editor's `domEventHandlers`.
- In a browser, CodeMirror's inline sizes go through the CSSOM, which the CSP allows (`docs/web-ui.md`; Chrome:
  `browser-check.md`).
- Line endings in an editable CodeMirror: `EditorState.create({ doc: "a\r\nb\rc\n" }).doc.toString()` is `"a\nb\nc\n"`,
  and with a `lineSeparator` facet any other `\n` or `\r` that enters (an arrow, a paste, the core's markers)
  stays an in-line character. `doc.toString()` always joins with `\n`; `state.sliceDoc()` uses the
  separator. Try a case with `state.update({ changes: { insert: "x\ny\n" } })` on a `\r\n` state, in a module outside
  `web/node_modules/` run by `nix develop -c node` (Node refuses type stripping inside `node_modules`).
