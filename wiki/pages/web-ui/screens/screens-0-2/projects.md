---
covers: [web/src/views/ProjectsScreen.svelte, web/src/views/ProjectScreen.svelte, web/src/views/LocalDiffScreen.svelte, web/src/views/IncomingScreen.svelte, web/src/views/ConflictScreen.svelte, web/src/lib/*.svelte, web/tests/projects.test.ts, web/tests/project-states.test.ts]
reviewed: 2026-10-31
---
# The project screens in the look of 0.2 (REQ-002 §2.2)

The project side of `README.md` (the library side and what both share are there), on the building blocks of
`../look/README.md`, inside the frame of `../shell.md`.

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
  first, the state as `StatusBadge`, a conflicted row tinted in the danger tone, *Resolve* a primary `Button` (its
  `aria-label` is still `resolve <path>`). Since 0.7 each file's writers in words and a *Draft* action:
  `../views/draft.md`.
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
the code-running marks stay in sight without scrolling sideways. Paths in titles wrap anywhere (`PageHeader`), in
`table.files` and the cards with `wrap="anywhere"`, in the incoming table with `wrap="words"` (`../look/README.md`, Where a
name wraps).

### Gotchas
- **A title's `.shown` belongs to `PageHeader`:** a screen's `h2 :global(.shown)` does not match, since the `h2` is
  the child component's. `PageHeader` wraps it; a screen needs no rule for it.
- `overflow-wrap: anywhere` inherited by a table in a `Card`: see `README.md`; the incoming table sets
  `normal`, and a path cell in `table.files` keeps `min-width: 9ch`.
- **A `position: absolute` element inside `main`** (a visually hidden label without a positioned ancestor) escapes
  `main`'s `overflow-x: auto` and widens the page.
- **The Vite dev server missed edits made with `sed -i`** (a new file replaces the old one): restart it before
  trusting a screenshot.
