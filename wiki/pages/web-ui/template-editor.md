---
covers: [web/src/views/TemplateEditorScreen.svelte, web/src/lib/template-editor/**, web/tests/template-editor.test.ts, web/tests/template-editor-draft.test.ts]
reviewed: 2026-11-02
---
# The template editor

The template editor screen writes a new template from scratch or changes a local one, checks the draft while it is
written, and saves the whole template as one library commit (TSK-085; REQ-004 §2.1–2.3, ADR-019). What the user
sees: `docs/web-ui.md`, Library and compose. The API it calls: `../server/template-editor-api.md`.

## The parts
| File | What it does |
|---|---|
| `views/TemplateEditorScreen.svelte` | `#/new-template` (reads `getLibrary` for `readAt`) or `#/template/<name>/edit` (`getTemplateForEditing`); owns the draft, hands it to the form with `bind:draft` |
| `lib/template-editor/draft.ts` | `Draft`, `draftOf` (the read), `emptyDraft`, `newFile`, `requestOf` (the request a check or save sends), `MERGE_TYPES`, `mergeTypeOf` |
| `lib/template-editor/draft-check.ts` | `DraftCheck`: `checkTemplate` `CHECK_PAUSE_MS` (250) after the last change; only the latest answer is used; marks by draft entry id |
| `lib/template-editor/TemplateForm.svelte` | Name (new only), description, entries, *Add a file*, *Save*; the check's refusal as a `role="status"` note, a save's as `ErrorBox` |
| `lib/template-editor/FileEntry.svelte` | One file as a `Card` (`aria-label` "file N", N its place among all entries): target, path, merge type, *Render*, content, `CodeMarks`, *Remove* |
| `lib/template-editor/ContentField.svelte` | `DescriptionEditor` for the text (its line endings kept, Tab leaves it), *Write* / *Preview* when the target is Markdown |

## How it decides what to send
- `requestOf` sends the whole template (ADR-019): links as `link`, variables as read (TSK-086 edits them).
- A stored file goes back as `kept` while its path and text are as read, or whenever its content cannot be written
  here (`kept`: `elsewhere` = no `ownPath`, `withheld`, `binary` = base64 content, `directory`); target, merge
  type and `render` can still change. Otherwise it is `written` at its path, or at its target when the path is
  blank. Sending unchanged files as `kept` keeps their bytes untouched, whatever the editor did to them.
- A blank description sends no `description` key (no description), as Compose does.
- The check runs on every change of what `requestOf` reads (a Svelte `$effect`); a new template without a name is not
  checked, since the check would only answer `invalid-name`. The answer lists entries in request order, so marks are
  matched to the draft by position at the time of the request.
- After a save the screen `replace`s itself with the template's screen, so Back skips the editor.

## Where its buttons are
*New template* is the Library header's primary action (*Compose a template* became secondary). *Edit template* sits
in the template screen's *Entries* card header, not the page header: `library-look.test.ts` pins the header's
actions to *Preview flattened* and *Compose a template*.

## Checked
- `template-editor.test.ts`: create, edit (changed, added, removed), marks before the save, refusals keeping the text
  (bad name, stale), the check's refusal, no shortcut from a field or the editor, a hostile name and Preview.
- `template-editor-draft.test.ts`: kept or written per file.

## Gotchas
- **Svelte's `ownership_invalid_mutation`:** a child that changes a prop object it was given without `bind:` warns in
  dev (Vitest prints it). The form owns the draft through `bind:draft`; `FileEntry` and `ContentField` change
  nothing themselves and report each change (`change`, `onchange`) for the form to apply.
- **Biome refuses Svelte's function bindings** (`bind:x={get, set}`, `noCommaOperator`), so a binding through a
  narrowed `{#each}` item is not available; the callbacks above avoid it.
- In tests, the *New template* name `Card` has `aria-label="name"`: look fields up as `:is(input, select)[aria-label]`.
- The stub's `rust` is a link and one file; `claude-base` (made up) has an own file, a withheld `.env`, a kept
  `hooks/check.sh` (`executable, script`) and a directory fragment.
