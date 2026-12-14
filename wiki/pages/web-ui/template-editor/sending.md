---
covers: [web/src/lib/template-editor/draft.ts, web/src/lib/template-editor/variables.ts, web/src/lib/template-editor/TemplateForm.svelte, web/src/lib/template-editor/FileEntry.svelte, web/tests/template-editor-targets.test.ts]
reviewed: 2026-12-14
---
# What the template editor sends

A check or a save sends the whole template the draft holds (ADR-019); which files go back `kept` or `written`, and
which variables the page refuses before anything is sent. The parts: `README.md`.

## Files and the description
- `requestOf` sends the whole template: links as `link`, variables as a list of `{ name, value }` (no `id`).
- A stored file goes back as `kept` while its path and text are as read, or whenever its content cannot be written
  here (`kept`: `withheld`, `binary` = base64 content, `directory`); target, merge type and `render` can still
  change. Otherwise it is `written` at its path, or at its target when the path is blank — except when the target
  contains a format-2 expression (`{{` or `}}`, `hasTemplateExpression`), in which case a blank path stays `""` rather
  than copying the expression as a filename (`FileEntry.svelte` updates its placeholder accordingly). Sending unchanged
  files as `kept` leaves their bytes untouched.
- A hand-made template's file kept outside `<name>/` (no `ownPath`, so its path starts blank) is editable: once
  changed it is `written` into the template's folder and the original stays, since the plan removes files under
  `<name>/` only (ADR-019 §1). The card says so above the editor.
- A blank description sends no `description` key, as Compose does.
- The check runs on every change of what `requestOf` reads (a Svelte `$effect`); an unnamed new template is not checked
  (it could only answer `invalid-name`). Marks match draft entries by their position in the request.
- After a save the screen `replace`s itself with the template's screen, so Back skips the editor.

## Variables
- **Names are checked here** before a save: the core's rule (`[A-Za-z_][A-Za-z0-9_]*`, not `project` or a Jinja literal;
  `../../core/library/templates/template-toml.md`) and a name given once. A refused one stops the save with a local
  `ApiError` `invalid-variable` (shown by `ErrorBox`), so nothing is sent. Why here: the field can say why while it is
  typed. The rule (`variables.ts`, `nameProblem`) is a copy of `crates/core/src/library/variables.rs` (`RESERVED_NAMES`,
  its words): change both together. The stub refuses with the same `nameProblem` (TSK-096), so a change to it changes
  the stub's refusal too.
- **A refused name is shown escaped** (TSK-097, REQ-004 §4): the field's reason (`problemOf`) and the save's refusal
  (`firstProblem`) name it in backticks through `typedText`, hidden characters as `\u{X}` as `Shown`'s `typed`
  shows a name, so a right-to-left override or a zero-width space cannot hide it or reorder the line. A blank name
  is not named (`variable 1: …`). The core escapes `"` and `\` too (`escaped`); the page's form is the one it uses
  for every typed name. The stub's refusals (`library-error`) name it through `shownOf` (`web/stub/names.ts`), which
  escapes `"` and `\` as the core does, so the same name reads slightly differently in the page and in the stub.
- The check still sends such a draft; the server answers `bad-request` (twice) or `library-error` (invalid).
- The server and the stub read variables back in name order, not in the order typed.
- These are the template's defaults; their precedence when it is applied is ADR-007's, unchanged
  (`../../core/library/templates/flattening.md`).
