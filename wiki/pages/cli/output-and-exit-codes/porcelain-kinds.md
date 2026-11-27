---
covers: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, docs/cli.md]
reviewed: 2026-11-20
---
# Porcelain records: the kinds

Which record kinds each command prints and the rules for their fields; the layout of the code is in `porcelain.md`.

`library`, `template`, `entry`, `variable`; `status` adds `applied` and `file`; `apply` adds `plan`, `change`,
`mark`, `warning`; `resolve` adds `resolved`; `update` adds `conflict`, `up-to-date`; `update --all` adds `project`,
`working-tree`, `outcome`; `unapply` adds `kept`, `unapplied`; `template new` and `template add` add `stored`,
`template add` also an `added` per added entry, each followed by its `mark`s (target as path; TSK-083), and one
`stored` last, also for a folder (TSK-109);
`library status` adds `library-warning` (word: `unreleased`, `unversioned`, `links-older`, `unreadable`); `show` adds a `version` per release, last;
`draft` adds `draft`, `draft-template`, `draft-own`, `draft-value` (name, value; per value of the draft, by name, after `draft-own`; `draft set-var`, `remove-var`, `draft show` and the apply review of the draft), `draft-file`, `draft-line` (source: template, `.` for the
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
