---
covers: [web/src/lib/description/**, web/tests/description-edit.test.ts, web/tests/description-first-line.test.ts]
reviewed: 2026-11-01
---
# A template's description

Built in TSK-074 (REQ-003 §2.3): shown rendered on the template's screen, Edit and Save, the first line in the
library list. What the user sees: `docs/web-ui.md`, Library and compose. What a save stores and refuses:
`../../core/library/writes/editing-descriptions.md`.

## The parts (`src/lib/description/`)
| File | What it does |
|---|---|
| `DescriptionEditor.svelte` | The raw Markdown in an editable CodeMirror: `editorBasics`, `line-endings.ts` (the text's own line endings), history, `defaultKeymap`, wrapping; every edit through `onchange`; `focus` takes the focus when it opens. No Tab binding, so Tab leaves it. For editing one and for writing a new one (Compose's `DescriptionDraft`, TSK-073, `../compose/README.md`) |
| `EditableDescription.svelte` | `MarkdownView` of `description.raw`, or "No description."; *Edit* only when `save` is given; then the editor, *Save*, *Cancel*. `save(text)` answers the stored `Label` or throws: the `ErrorBox` shows the refusal and the editor keeps the text. Cancel and a save give the focus back to *Edit* |
| `first-line.ts` | `firstLine(label)`: the first line with more than spaces, as a `Label`. It splits `shown` at its escaped `\n` / `\r\n`, reading each `\x` escape as one unit, so a text's `\\n` is no break; `raw` is split at the same index |

## The screens
- `TemplateScreen` puts it in a *Description* card, its `#` an `h4` under the card's `h3` (`README.md`). It sends
  the `commit` of `getTemplate` as `readAt`, and after a save the commit that save answered, or its second save
  would be refused as stale. Screens remount per navigation (`{#key shown}` in `App.svelte`), so a plain `let` holds it.
- Every listed template offers Edit: subscriptions do not exist yet (ADR-005), and the contract has no read-only
  mark. When they come, the screen leaves out `save` for one.
- `LibraryScreen` shows `firstLine` through `Shown`: plain text, never rendered. The server's `shown` escapes `"`
  as `\"`, so markup reads as `<b onclick=\"…\">`.
- Rendering uses `raw`, as a Markdown file's preview uses the file's text: the renderer and allowlist
  (`README.md`) make it safe and show hidden characters as `\u{X}`.

## Checked
- Tests: `description-first-line.test.ts` (lines from `shown`) and `description-edit.test.ts` (screen, heading
  levels, Save, Cancel, a second save, a stale save, a key typed in the editor, a hostile description).
- In Chrome against `ctxm serve` (TSK-074, `../checks/browser-check.md`, the tester's `m1-lib.mjs`, now
  `scripts/browser/lib/`): a library with a
  Markdown and a hostile description; 1280 and 400 px, light and dark, no sideways scroll; Edit by Tab and Enter, the
  editor focused, `l p c` typed without a shortcut; Save made one commit; a save after an outside one showed
  `library-changed` and kept the text; nothing ran, no CSP violation besides the control.

## Gotchas
- **The stub's commit after a save is fixed** (`DESCRIBED_COMMIT`): a second save, from the test or the page, does
  not move it. A stale save in a test needs a page that read the template before the first save.
- `$state(description)` from a prop is a `state_referenced_locally` warning (`scripts/lint.sh` fails); a writable
  `$derived(description)` holds the saved one until the prop changes.
