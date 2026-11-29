---
covers: [web/tests/**]
reviewed: 2026-11-28
---
# Testing the web UI with happy-dom and CodeMirror

Component tests mount `App` in happy-dom and click through it, and CodeMirror and the merge view run there too. The stub
they talk to: `stub-and-tests.md`.

- Component tests mount `App` and click through it; a button or link is found by its text or `aria-label`
  (`click`). Two controls with one text (the sidebar's "Compose", a confirm button) make it click the wrong one:
  name them apart.
- A part that is not a control: a note by its role and words (`texts(root, '[role="status"]')`, the one saying
  them), a card by its label (`labelled`), its parts from there; a class only as a last resort.
- The address and `history` live as long as the test file in happy-dom: `mountApp` starts a test at `/` with no
  history entry (a new tab); `reloadApp` mounts again in the same tab (a reload, or after `history.replaceState` a
  typed or bookmarked address). `history.back()`/`forward()` fire `popstate`; a `settle()` lets the screen show.
  `goBack()` (`helpers.ts`) does both: the browser's back button, as the UI has none. Forward has no helper:
  `history.forward()` then `settle()` (`unsaved.test.ts`).
- A key press is a `keydown` dispatched at `document.activeElement` (bubbling, cancelable): with a modal dialog
  shown the focus is in it, so a key sent to `document.body` would skip where the browser sends it
  (`unsaved-keys.test.ts`). `press(key, target?, modifiers?)` (`helpers.ts`) sends one, at the focus unless a target
  is given, and answers whether a handler took it. happy-dom runs `<svelte:window onkeydowncapture>` before the
  delegated handlers, as Chrome does.
- `helpers.ts` also types into the `name` field (Compose, the template editor) with `typeName`, which sets the value
  and fires `input`, and finds the leave question with `leaveQuestion`. A test file defines no copy of these.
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
- A reviewer may not write in `web/`, and Vitest includes only `web/tests/**/*.test.ts`. To probe by hand: copy
  `web/` (without `node_modules`, `dist`) into `ctxm/tmp/<task-name>/web`, symlink its `node_modules` to the
  worktree's and `ctxm/tmp/<task-name>/docs` to the worktree's `docs/` (the stub reads
  `../docs/api/openapi.yaml`), put the probe in `tests/`, run
  `nix develop --command bash -c "cd <copy> && node_modules/.bin/vitest run tests/<probe>.test.ts"` (~2 s), then
  delete the copy. `npx` is not on the host PATH.
