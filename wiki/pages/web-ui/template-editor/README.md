---
covers: [web/src/views/TemplateEditorScreen.svelte, web/src/lib/template-editor/**]
reviewed: 2026-11-02
---
# The template editor

The template editor screen writes a new template from scratch or changes a local one, its variables included, checks
the draft while it is written, and saves the whole template as one library commit (TSK-085, TSK-086; REQ-004
§2.1–2.3, §3.2, ADR-019). User view: `docs/web-ui.md`, Library and compose; API:
`../../server/template-editor/README.md`.

| Item | What it covers |
|---|---|
| `sending.md` | What a check or a save sends: kept or written files, the description, the variables and their names |
| `checked.md` | Its tests and browser checks, and the gotchas met building it |

## The parts
| File | What it does |
|---|---|
| `views/TemplateEditorScreen.svelte` | `#/new-template` (reads `getLibrary` for `readAt`) or `#/template/<name>/edit` (`getTemplateForEditing`); owns the draft, hands it to the form with `bind:draft` |
| `lib/template-editor/draft.ts` | `Draft`, `draftOf` (the read), `emptyDraft`, `newFile`, `requestOf` (the request a check or save sends), `MERGE_TYPES`, `mergeTypeOf` |
| `lib/template-editor/draft-check.ts` | `DraftCheck`: `checkTemplate` `CHECK_PAUSE_MS` (250) after the last change; only the latest answer is used; marks by draft entry id |
| `lib/template-editor/TemplateForm.svelte` | Name (new only), description, variables, entries, *Add a file*, *Save* (a refused variable stops it here); the check's refusal as a `role="status"` note, a save's as `ErrorBox`; both show the error through `ErrorBox`'s `errorText`, so a long name wraps the same way (`../screens/look/wrapping.md`) |
| `lib/template-editor/FileEntry.svelte` | One file as a `Card` (`aria-label` "file N", N its place among all entries): target, path, merge type, *Render*, content, `CodeMarks`, *Remove* |
| `lib/template-editor/ContentField.svelte` | `DescriptionEditor` for the text (its line endings kept, Tab leaves it), *Write* / *Preview* when the target is Markdown |
| `lib/template-editor/VariablesCard.svelte` | The *Variables* card (`aria-label` "variables", `bind:variables`): name, default (a `textarea`, so a stored line break survives), *Remove*, *Add a variable*; a refused name's reason under its row (`aria-describedby`) |
| `lib/template-editor/variables.ts` | `DraftVariable` (an `id` keys the row while its name changes), `problemOf` (the field's reason), `firstProblem` (the save's refusal), `nameProblem` (the core's rule alone, which the stub uses too) |

## Where its buttons are
*New template* is the Library header's primary action (*Compose a template* became secondary). *Edit template* sits
in the template screen's *Entries* card header, not the page header: `library-look.test.ts` pins the header's
actions to *Preview flattened* and *Compose a template*.
