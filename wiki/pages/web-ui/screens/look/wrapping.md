---
covers: [web/src/lib/Shown.svelte, web/src/lib/ui/PageHeader.svelte, web/src/lib/ErrorBox.svelte, web/tests/ui.test.ts, web/tests/template-editor-error-wrap.test.ts]
reviewed: 2026-11-05
---
# Where a name wraps

Part of the look (`README.md`). Set once each, never per screen (TSK-062).

| Where the name is | What wraps it |
|---|---|
| A screen's title, names in it included | `PageHeader` |
| A name in a body | `Shown`'s `wrap` prop: none keeps `pre` (a table's columns); `"anywhere"` wraps anywhere with every space kept; `"words"` breaks a word only where it must (a table cell whose column must not shrink to one character) |
| A name the user typed | `Shown`'s `typed` prop (TSK-064), with the same `wrap`; the "Not found" screen shows the typed names this way (TSK-066) |
| An error's message, names in it included | `ErrorBox`'s `errorText` snippet (`pre-wrap`, wraps anywhere): the box and any note that quotes a refusal, such as the template editor's check (DEF-005) |
| The breadcrumb | `../shell.md` |

The page fills the window and long lines in the file viewer wrap (TSK-065): `../shell.md` for the frame,
`../screens-0-2/README.md` for the viewer.
