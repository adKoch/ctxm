---
covers: [web/src/views/**, web/src/lib/*.svelte, web/tests/projects.test.ts, web/tests/project-states.test.ts]
reviewed: 2026-10-31
---
# The screens in the look of 0.2 (REQ-002 §2.2)

The screens on the building blocks of `look.md`, inside the frame of `shell.md`. One section per side.

## Projects
Restyled in TSK-059: `ProjectsScreen`, `ProjectScreen`, `LocalDiffScreen`, `IncomingScreen`, `ConflictScreen`, and
the shared `DiffLines`, `CodeMarks`, `ErrorBox`, `ResolutionReviewPanel` (now on tokens, no literal colour).

- **Projects** is a grid of cards (`ul.projects > li.<presence>`, a `Card` each): the path (a link button, or plain
  text when missing), a summary of the file states and the templates. The summary is one badge per state needing
  attention (`1 conflicted`, `1 unreadable`, in `STATE_TONES`'s tones), `clean` when every file is `unchanged`, or
  `missing` for a folder gone from disk. `listProjects` has no states, so each present project's card calls
  `getProjectStatus` (read-only GET, the 0.1 operation); a missing project is never asked, and a refusal shows in its
  card only.
- **Project**: `PageHeader` with *Local diff* and *Incoming changes* as actions; files in `table.files`, conflicted
  first (the server's order within each group), the state as `StatusBadge`, a conflicted row tinted in the danger
  tone, *Resolve* a primary `Button` (its `aria-label` is still `resolve <path>`).
- **Local diff**: one `Card` per file (`.file-diff`), its state's badge in the header.
- **Incoming**: the review table in a card; `CONFLICT`, warnings and *content withheld* are badges, `EXECUTABLE` and
  the code-running marks stay as in 0.1 (ADR-008); a row that runs code has a danger bar on its left.
- **Diffs** (`DiffLines`): besides the tinted background and the sign, an added line has a bar in
  `--badge-success-text` on its left and a removed one in `--badge-danger-text`, so the two differ in both themes
  without telling by colour hue alone. Both bars are over 3:1 against their line's background in either theme.
- **Merge view**: the editor and its behaviour are untouched; *Review the resolution* and *Confirm and resolve* /
  *Review again* are primary buttons, the review is a `Card` inside `.review`.

### At 400 px
`table.files` and the incoming table become one block per row under 40rem (the frame's breakpoint): no header,
cells wrapping in a row, "template" and "merge type" written before their cells by CSS `::before`, so *Resolve* and
the code-running marks stay in sight without scrolling sideways. Paths in titles wrap anywhere.

### Gotchas
- **A title's `.shown` belongs to `PageHeader`:** a screen reaches it with `section :global(h2 .shown)` (its own
  `section` first). `h2 :global(.shown)` no longer matches, since the `h2` is the child component's.
- **`Card`'s body sets `overflow-wrap: anywhere`:** a table inside inherits it and a narrow window splits every word
  letter by letter. Set `overflow-wrap: normal` on the table.
- **A `position: absolute` element inside `main`** (a visually hidden label without a positioned ancestor) escapes
  `main`'s `overflow-x: auto` and widens the page.
- **The Vite dev server missed edits made with `sed -i`** (a new file replaces the old one): restart it before
  trusting a screenshot.
