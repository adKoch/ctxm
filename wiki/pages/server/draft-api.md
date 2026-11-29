---
covers: [crates/server/src/api/draft.rs, crates/server/src/api/draft/**, crates/server/src/api/status.rs, crates/server/src/api/incoming.rs, crates/server/tests/contract/drafts.rs, crates/server/tests/contract/several_templates.rs, crates/server/tests/contract/draft_support.rs]
reviewed: 2026-11-28
---
# Several templates, the own layer and the draft's preview in the API

What the contract answers (0.6.0 for TSK-162, REQ-009 §2.4, §2a.4, §2a.7; 0.7.0 adds `changedTemplates` and `clashes`)
for projects with several templates, their own layer and their draft, read-only: the web UI never writes a draft
(TSK-163 reads these answers).

## Status (`getProjectStatus`)
- `templates` lists the history's templates in the order they were added (the flattening order).
- Each file adds `templates` (every template writing it, lock order, never `.`) and `own` (the project's own layer
  writes it too). The UI words the own layer, as the CLI says "the project's own" (`../cli/draft-command/README.md`).
- `template` keeps 0.5.0's meaning, the porcelain `file` record's first writer: `.` for a file only the own layer
  writes. It is deprecated for display (Leader, TSK-162 review): the UI shows `templates` and `own`, never it. The
  contract test rebuilds the porcelain record from `template`, the rest of `templates` and `own`.

## Incoming update (`getIncoming`)
- Every template is planned as one whole, as `ctxm update` plans it (`update::plan_update` with the first template
  as the request's, `../core/history/plans/update/whole.md`); several templates are no refusal any more. Since
  contract 0.7.0 each moves to its own pin (`../core/history/plans/update/pins.md`). A project with none is
  `409 not-applied`; a recorded version whose release moved or is gone is `422 plan-refused`.
- `templates` lists them in order; `template`, `fromCommit` and `toCommit` are the first one's, as the CLI's `plan`
  record: `toCommit` is its pin after the update, which can be an older release commit than `fromCommit`.
- `clashes` is the plan's clash warning (`plan-warnings/README.md`).

## Draft preview (`getDraftPreview`, `GET /projects/draft?project=`)
- `api/draft.rs`: `read_draft`, then `preview_draft` (`../core/history/ctxm-folder/draft-preview.md`) at the
  library's `HEAD` with source `local` and `ProjectBuiltins::of_folder(<registered path>)`, so `planId` is the one
  `ctxm -C <project> draft show --porcelain` prints in its `draft` record and `ctxm apply --yes` applies.
- The answer: the draft's `templates` and `own` targets, `draftCommit` (plain text: `draft.toml` is input from
  outside, so it need not be hex), `commit`, `libraryChanged`, `planId`, `files`, `clashes` (`plan-warnings/README.md`).
- Each file (`api/draft/previewed.rs`) is an incoming `ReviewedFile` (flattened; `marks` are the code marks) plus
  `managed` (`PreviewFile::managed`: false once the draft drops what writes it), `content` (`Content`, null when
  absent after), `lineSources` (one per content line: `template` with its name, which can be a linked template's
  not listed in `templates`; `own`; `existing`) and `diff`
  (`PreviewFile::diff`). A denylisted file keeps its review and `managed`, with no content, sources or diff.
- Refusals: unregistered `404 not-registered`; no draft `409 no-draft`; a stored draft that does not read or breaks
  a draft rule `409 draft-unreadable`; a draft without templates or one that cannot be planned `422 plan-refused`
  (`api/refusal.rs`). A project without a lock but with a draft is previewed, as `preview_draft` plans a new folder.

## Tests
Contract tests on `draft_support.rs`: templates `game-code` and `nix` both writing `CLAUDE.md` and the owner's
`project.md` as own part, built through the binary (`apply`, `draft add`, `draft add-file`, `apply --yes`).
`several_templates.rs` checks status and incoming against `ctxm status` and `update --dry-run`; `drafts.rs` checks the
preview against `draft show` (the `draft` record, `draft-line` sources) after a library commit, and the refusals,
with the project unchanged. The denylisted file of a preview: `withheld.rs` (a draft on `secrets_applied`).
