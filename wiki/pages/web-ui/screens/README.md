---
covers: [web/src/**, web/stub/**]
reviewed: 2026-11-09
---
# Screens, shell and look

The screens of the web UI, their addresses, the shell and the look.

| Item | What it covers |
|---|---|
| `structure.md` | The `web/` layout, the screens and conventions |
| `addresses/` | Every screen's address in the fragment; history entries; the token kept out; `addresses/unsaved.md`: asking before unsaved text is dropped |
| `look/` | Tokens, light and dark, building blocks; `look/wrapping.md`: where a name wraps; `look/gotchas.md`: CodeMirror colours, fonts |
| `operations.md` | API operations the UI calls; what stays CLI-only |
| `shell.md` | The frame: sidebar, breadcrumb, links that open screens |
| `screens-0-2/` | The library screens in the look of 0.2 (layout, wrapping names, `screens-0-2/library-gotchas.md`) and `screens-0-2/projects.md`: the project screens and merge view (cards, badges, diffs, narrow windows) |
| `shortcuts/` | The filter of Library and Projects (README); the keyboard shortcuts and when they never fire (keys) |
| `library-views.md` | The Library's switch between List, Outline, Graph and Network; filter and sort across views |
| `draft.md` | A project's templates and own layer on its page; the draft screen with each line marked by where it comes from |

## Where new content goes
The folder holds 9 items besides this page, its limit: a new page goes inside the folder of its topic. A task
writes its own page and adds one line to this table, so concurrent tasks touch different files:
- `shortcuts/`: keyboard shortcuts and the filter (TSK-060).
- `screens-0-2/README.md` (library side) and `screens-0-2/projects.md` (project side): notes on the restyled screens.
`structure.md` gets only a table row or a convention line, never a section.
