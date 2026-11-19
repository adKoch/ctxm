---
covers: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, docs/cli.md]
reviewed: 2026-11-19
---
# Porcelain records

Split from `output-and-exit-codes/README.md` (TSK-016). The rules (ADR-014) are there; the format for users is
`docs/cli.md` (`--porcelain` format), which lists every record and its fields.

## Layout (`crates/cli/src/porcelain.rs`)
Tab-separated records whose first field is the kind; every field goes through `record`, which escapes it with the
core's `escaped`. Split by what the records describe, so no file passes the 200-line limit (TSK-016, from the
TSK-035 review):
- `porcelain.rs`: `record`, and the records of `show`, `templates`, `status`, `resolve`, `library`, `serving`,
  `applied`, `up-to-date`, `unapplied` (with `TemplateLeft`: the template's files still managed, still listed or
  not); re-exports the rest.
- `porcelain/plan.rs`: a review's records, `apply_plan`, `update_plan` and `unapply_plan` (`plan`, `change`,
  `conflict`, `mark`, `warning`, `kept`) through a private `FileFacts`, and `marks`/`update_marks`/`unapply_marks`,
  which the reviews share.
- The fixed words of classifying fields are the core's (`crates/core/src/words.rs`, TSK-047): `name()` on
  `ChangeKind`, `UpdateChange`, `UnapplyChange`, `KeptReason`, `CodeRisk` and `WarningKind`. The API's enums use the
  same methods, so the UI and the CLI cannot disagree; a new word goes into `docs/api/openapi.yaml` too.
- `porcelain/draft.rs`: `draft`'s records (TSK-161); the source field of `draft-file`/`draft-line` comes from
  `commands/draft/lines.rs` (`Origin::source`).
- `porcelain/projects.rs`: `update --all`'s `project`, `working-tree` and `outcome`.
- `porcelain/authored.rs`: `template new`/`add`'s `stored`, and one entry's `added` with its `mark`s from `Added`
  (`commands/template/stored.rs` builds one per appended entry from the plan; TSK-092). `added` returns no
  `stored`: the caller prints it once, after every entry (TSK-114). The human `!! CAN RUN CODE` line under the
  added file is the apply review's `code_mark` (`commands/apply/review.rs`), so the wording cannot drift.

## Kinds
`library`, `template`, `entry`, `variable`; `status` adds `applied` and `file`; `apply` adds `plan`, `change`,
`mark`, `warning`; `resolve` adds `resolved`; `update` adds `conflict`, `up-to-date`; `update --all` adds `project`,
`working-tree`, `outcome`; `unapply` adds `kept`, `unapplied`; `template new` and `template add` add `stored`,
`template add` also an `added` per added entry, each followed by its `mark`s (target as path; TSK-083), and one
`stored` last, also for a folder (TSK-109);
`draft` adds `draft`, `draft-template`, `draft-own`, `draft-file`, `draft-line` (source: template, `.` for the
project's own, empty for a line on disk), `draft-out`, `draft-dropped`, `no-longer-managed` (path; a `keep` file the
lock no longer names after the draft: after its `draft-file` in `draft show`, after every file's records in `apply`
of the draft; TSK-172); `apply` of the draft adds no other: `draft` and the setup's records, then an update's
(`draft_apply_plan`, `plan::update_files`; no `plan` record, TSK-170);
`serve` adds `serving` (address with the token, port, token; TSK-047), the only line `serve` prints on stdout besides
`library`. Later commands add kinds; existing kinds keep their fields.

- A field that classifies holds a fixed word from a `match`, never a `Display` sentence (which may be reworded):
  change kinds, `mark` reasons and `warning` kinds (TSK-037), the `working-tree` states. The `outcome` words come
  from `Ending::word` in `commands/update/all/summary.rs`, a `match` too.
- A trailing field is how a record grows (TSK-166): `file` gives a file's templates after the third field, which
  stays the first one, so a project with one template prints 0.6's records. The own layer is `.` there, last
  (alone for a file only it writes), as in the lock.
- An up-to-date `update` prints `up-to-date` (one per template; `porcelain::up_to_date` gives only that record,
  `commands/update.rs` adds the conflicts) and then a `conflict` per file still conflicted, as the human output
  names them (TSK-016); before, scripts had to ask `status`.
- `update --all` prints each project's records after its `project` record (a skipped project has none), and the
  `outcome`s last, one per registered project in path order.

Tests: `porcelain/tests.rs`, `porcelain/plan/tests.rs`, `porcelain/authored/tests.rs`.
