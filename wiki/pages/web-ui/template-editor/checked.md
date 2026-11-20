---
covers: [web/tests/template-editor.test.ts, web/tests/template-editor-error-wrap.test.ts, web/tests/template-editor-draft.test.ts, web/tests/template-editor-variables.test.ts, web/tests/template-editor-json.test.ts, web/src/lib/template-editor/**]
reviewed: 2026-11-09
---
# How the template editor is checked

Its Vitest files against the stub, what was checked in Chrome, and the gotchas met building it (TSK-085, TSK-086).
The parts: `README.md`. Svelte and Biome traps of the web code: `../../development/web/gotchas.md`.

## Checked
- `template-editor.test.ts`: create, edit (changed, added, removed), marks before the save, refusals keeping the text
  (bad name, stale), the check's refusal, no shortcut from a field or the editor, a hostile name and Preview.
- `template-editor-draft.test.ts`: kept or written per file.
- `template-editor-json.test.ts` (TSK-108): a `.claude/settings.json` target offers `json-merge` and
  `json-override` and saves with either; the contract's `MergeType` and `Warning` enums equal the client types (a
  `Record` over each type, so a missing word fails `svelte-check`), the editor's `MERGE_TYPES` and the stub's.
- `template-editor-variables.test.ts`: added, changed (to two lines) and removed, read back; a bad, a reserved and a
  twice-given name refused with its reason, kept, nothing sent; a name with a right-to-left override, a zero-width
  space or a control character named escaped in the field and the refusal (TSK-097). `client-authoring.test.ts`
  checks the stub names such a name escaped, with the core's reason once.
- `template-editor-error-wrap.test.ts` (DEF-005): `ErrorBox`'s compiled `.message` style keeps `pre-wrap` and wraps
  anywhere, and the check's note and a refused save's box carry that same scoped class. Happy-dom lays nothing out,
  so the width itself is seen only in Chrome (the tester's per-element check at 400 px).
- In Chrome on the Vite dev server (TSK-086): the *Variables* card at 400 px, light and dark, no sideways scroll,
  contrast passes, keyboard only (Tab to *Add a variable*, Enter, Shift+Tab to the new name, Tab to its default and
  *Remove*). A row's long unbroken name scrolls inside its field.

## Gotchas
- **Svelte's `ownership_invalid_mutation`:** a child changing a prop object not passed with `bind:` warns in
  dev. The form owns the draft through `bind:draft`; `FileEntry` and `ContentField` report each change (`change`,
  `onchange`) for the form to apply. `VariablesCard` gets `bind:variables` and binds its fields to each row
  (`bind:value={variable.name}`), which is allowed: the array is bound, not narrowed.
- **Biome and a snippet's parameter** (TSK-104, Biome 2.4): Biome flags every `{#snippet name(param)}` parameter
  unused (it does not see the markup use it), and neither a `biome-ignore` HTML comment (`unknownRule`) nor a
  `biome-ignore-all` in the script reaches it, so `ErrorBox`'s `errorText` names it `_error`. Its `export { errorText }`
  from `<script module>` needs a `biome-ignore lint/style/useExportType`: `scripts/format.sh` would otherwise turn it
  into `export type`, which drops the snippet.
- **Biome refuses Svelte's function bindings** (`bind:x={get, set}`, `noCommaOperator`), so a binding through a
  narrowed `{#each}` item is not available; the callbacks above avoid it.
- In tests, the *New template* name `Card` has `aria-label="name"`: look fields up as `:is(input, select)[aria-label]`
  (add `textarea` for a variable's default), or by `input[name="name"]`.
- The stub's `rust` is a link and one file; `claude-base` (made up) has an own file, a withheld `.env`, a kept
  `hooks/check.sh` (`executable, script`) and a directory fragment. No stub template has variables: a test saves
  one with them first.
