---
covers: [web/src/views/DraftScreen.svelte, web/src/lib/draft/**, web/src/views/ProjectScreen.svelte, web/src/views/ProjectsScreen.svelte, web/src/views/IncomingScreen.svelte, web/stub/draft-cases.ts, web/stub/clash-cases.ts, web/tests/clash-warning.test.ts, web/tests/draft*.test.ts, web/tests/project-templates.test.ts, web/tests/project-instances.test.ts]
reviewed: 2026-12-14
---
# A project's templates and its draft in the web UI

How the UI shows several templates, the own layer and a draft preview, read-only (TSK-163; REQ-009 §2.4, §2a.7;
REQ-014), from contract 0.8.0's answers (`../../../server/draft-api.md`).

## Project page
- `ProjectScreen`, `DraftSetup`, `IncomingScreen` and `ProjectsScreen` display each instance's canonical `label`
  (`<name>` or `<name>(p1,p2)`) via `Shown` and structured `presets` via `lib/draft/PresetBadges.svelte`, keyed by
  `label.raw`. `ProjectsScreen` renders `status.templates` from `getProjectStatus` rather than `project.templates` from
  `listProjects` because `registry.toml` keys registrations by bare template name (falling back to `project.templates`
  if missing/unreadable; `stub/draft-cases.ts` matches); `WrittenBy` shows canonical labels too.
- Each file's writers come from `FileStatus.templates` and `own` through `lib/draft/WrittenBy.svelte`: template names
  (`Shown`), then "the project's own" in italics. The deprecated `template` field (`.` for an own file) is never
  shown.
- A project with more than one template or any own file is *layered*: the column reads *Written by* (narrow:
  "written by " before the cell) and the templates card says they are in the order they apply. Otherwise it reads
  *Template*, as in 0.6.
- `lib/draft/project-parts.ts` decides both: `isLayered` and `hasDraft`. The *Draft* action appears once
  `getDraftPreview` answers anything but `409 no-draft`, so a draft that does not
  read or plan still opens its screen, which shows the server's refusal. The page asks twice (page, then screen);
  accepted for a read-only GET.

## Draft screen (`#/project/<path>/draft`)
- `lib/draft/`: `words.ts` (the CLI's words: `OWN`, `EXISTING`, `NO_LONGER_MANAGED`; `writersOf`, `markedLines`,
  `isLeftBehind`; the screen's own `pinWords`), `DraftSetup` (templates in order, own targets, the library-moved
  note), `DraftFileTable` (one row per file, *Show*), `DraftFile` (the opened file), `MarkedLines`, `ReviewNotes`
  (also used by the incoming review), `ClashWarning` (also the incoming screen's).
- A file left behind is `change === "keep" && !managed`, the CLI's `kept_unmanaged`
  (`crates/cli/src/porcelain/draft.rs`) (`../../../cli/draft-command/README.md`): a warning badge in its row and a note
  when opened.
- `markedLines` splits content as the contract counts `lineSources` (after each LF, a last line without one counted)
  and drops a CRLF's CR; other hidden characters show as `\u{X}` (`typedText`). Base64 content gets no lines.
- Each line's source is a `Badge` holding the words (or the template's name), tone info / accent / neutral as a second
  sign only. A template line can name a linked template not in `DraftPreview.templates`.
- `ClashWarning` shows a plan's `clashes` on this screen and the incoming one: per group the template, its two pins
  in words (`version 2.0`, `commit 3f2c1a9e0b7d`), the entries as `fragment → target`, and the remedy (`removedBy`)
  or "No newer release removes this clash."; a remedy only the draft's plan has (`getIncoming` names none). `unread`
  shows a `WarningNote` (`role="status"`) headed by the badge "clashes not read", saying this does not mean nothing
  clashes; no groups shows nothing. Names are `Shown` labels; the `warning: clash` badge is the word beside the
  warning tone.
- `draftCommit` is text from outside (`draft.toml`): shown through `typedText`, never as a Label.
- `409 no-draft` shows a `role="status"` note, not an error box.

A new screen kind needs `navigation.ts`, `routes.ts`, `App.svelte` and `lib/shell/trail.ts`'s `sectionOf` and `trailOf`
(`trailOf` is exhaustive: svelte-check fails without it); the draft's breadcrumb is Projects › project › Draft.

## Stub and tests
`stub/draft-cases.ts`: `/home/me/shooter` (`SEVERAL`) from the examples `severalTemplates` (status, incoming) and
`addingNix` (draft), plus `rules.md` (a `claude-base` line, hostile own lines) and a withheld `.env`. Every other
stub project answers `no-draft`. `stub/clash-cases.ts` gives `SEVERAL`'s plans the examples' clash groups and one of
names the server can send (markup, quotes, an NBSP); `loseClashes` makes them `unread`. Tests: `draft.test.ts`,
`draft-words.test.ts`, `clash-warning.test.ts`, `project-templates.test.ts`, `project-instances.test.ts`.
