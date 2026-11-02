---
covers: [web/src/**, web/stub/**]
reviewed: 2026-10-31
---
# Screens, shell and look

The screens of the web UI, their addresses, the shell and the look.

| Item | What it covers |
|---|---|
| `structure.md` | The `web/` layout, the screens and conventions |
| `addresses.md` | Every screen's address in the fragment; history entries; the token kept out |
| `look.md` | Tokens, light and dark, building blocks |
| `wrapping.md` | Where a name wraps: header, body, typed names |
| `operations.md` | API operations the UI calls; what stays CLI-only |
| `shell.md` | The frame: sidebar, breadcrumb, links that open screens |
| `screens-0-2.md` | The library screens in the look of 0.2: layout, wrapping names, gotchas |
| `screens-0-2-projects.md` | The project screens and merge view in the look of 0.2: cards, badges, diffs, narrow windows |
| `shortcuts.md` | The filter of Library and Projects; the keyboard shortcuts and when they never fire |

## Where new content goes
The folder is full (10 items): a new page needs a merge or a sub-folder. A task writes its own page and adds one line
to this
table, so concurrent tasks touch different files:
- `shortcuts.md`: keyboard shortcuts and the filter (TSK-060).
- `screens-0-2.md` (library side) and `screens-0-2-projects.md` (project side): notes on the restyled screens,
  split by side in TSK-059 once the shared page passed 500 words.
`structure.md` gets only a table row or a convention line, never a section.
