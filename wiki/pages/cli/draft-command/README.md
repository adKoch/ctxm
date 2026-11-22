---
covers: [crates/cli/src/commands/draft.rs, crates/cli/src/commands/draft/**, tests/e2e/tests/cli_draft*.rs]
reviewed: 2026-11-22
---
# `ctxm draft`

The subcommands that make a project's draft and read its result before anything is written (TSK-161; REQ-009
§2.3–2.5, §2a.1–2a.3, §2a.7). The core does the work (`../../core/history/ctxm-folder/draft.md`,
`draft-preview.md`); user-facing description: `docs/cli.md`. Applying a draft is TSK-170.

## Modules (`commands/draft/`)
- `arguments.rs`: the clap `DraftCommand`, kept beside the command (re-exported by `commands.rs`) because `cli.rs`
  is already past 200 lines.
- `edit.rs`: `add`, `remove`, `add-file`, `remove-file`. Each reads the stored draft or, with none, `start_draft` at
  the library's `commit()` (so the library is opened for every edit), changes it, and stores it with
  `compose_draft` + `write_all`. The core's checks (`Draft::validate`) refuse a target inside `.ctxm/` or an unsafe
  path; the CLI adds only "already in the draft" / "not in the draft". `add` checks the template with `flatten`, so
  an unknown or broken template is refused with the library's own message before anything is written.
- `show.rs`: reads the draft (none: `no_draft`), `preview_draft` at the library's current commit with source
  `local` (`apply::SOURCE`, the CLI's one name for the library section) and the project builtins of
  `apply::project_builtins`.
- `out.rs`: `--out`. Refuses a folder whose real path (`canonicalize` of the longest existing part, plus the rest)
  is inside the project's real path; a `..` below the existing part (its folder cannot be resolved) is refused too.
  Then refuses a folder that is a file or not empty, creates it, and writes the present files through a
  `ProjectDir` rooted there (all or nothing, no symbolic links followed, executable flags kept).
- `lines.rs`: `Origin` and `marked_lines`, the one place a `LineMark` becomes a line's source, shared by the plain
  text and the porcelain. `printed.rs`: the plain text and porcelain of edits, the list and the drop.

## Words
- The own layer is "the project's own" for people (`status::OWN`, the one name `status`, `apply` and `draft` use),
  never the lock's `.`; porcelain uses `.` (a template name never is one). A line already on disk is "already in
  the file", and an empty source field in `draft-line`.
- A `keep` file the lock no longer names after the draft (`PreviewFile::managed` false: a dropped template's or own
  part's file you edited or deleted, `../../core/history/plans/update/dropped-files.md`) is "kept as it is; no longer
  managed" (`porcelain::KEPT_UNMANAGED`, decided by `porcelain::kept_unmanaged`, TSK-172): after the list line, in
  `show <file>`'s heading, in the apply review (`apply-command/draft.md`), and `no-longer-managed` in porcelain.
  Both live in `porcelain/draft.rs`, re-exported by `porcelain`, so plain text and porcelain share one test.
- Line text is escaped with `library::escaped_keeping_lines`, the content grammar `diff` uses (public since
  TSK-172): control and invisible characters as `\u{X}`, quotes and backslashes as they are. Porcelain fields still
  go through `escaped`.

## Tests
Unit: `commands/draft/tests.rs` (lines, origins, the existing part of `--out`). E2e: `cli_draft.rs` (the
scenarios), `cli_draft_refusals.rs`, `cli_draft_kept.rs` (a file left behind, in `draft show` and the apply review;
a line escaped as `diff` escapes it), on `apply_sandbox::ApplySandbox`. The `--out` guard has a refusal per branch: a
link from outside into the project with a missing folder below it (only `canonicalize` catches it), a `..` below the
existing folders, `.`/a relative folder, a folder in use. A failed write leaves the folders `create_dir_all` made.
