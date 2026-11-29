---
covers: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, docs/cli.md]
reviewed: 2026-11-29
---
# Porcelain records: the kinds

Which record kinds each command prints and the rules for their fields; the layout of the code is in `porcelain.md`.

`library`, `template`, `entry`, `variable`; `status` adds `applied` (a version pin's version is its last field), `version-warning`
(`unreleased`, `newer-version`, `links-older`), `clash` and `file`; `apply` adds `plan`, `change`, `mark`, `warning`, and
ends with an `applied` per template; `resolve` adds `resolved`; `update` adds `conflict`, `up-to-date` per template, and `mark <template> downgrade` after `plan`; `update --all` adds `project`,
`working-tree`, `outcome`; `unapply` adds `kept`, `unapplied`; `template new` and `template add` add `stored`,
`template add` also an `added` per added entry, each followed by its `mark`s (target as path; TSK-083), and one
`stored` last, also for a folder (TSK-109);
`draft` adds `draft`, `draft-template`, `draft-pin`, `draft-own`, `draft-value` (name, value; per value of the draft, by name, after
`draft-own`; printed by `draft set-var`, `remove-var`, `draft show` and the apply review of the draft, which also names
a `--var` value), `draft-file`, `draft-line` (source: template, `.` for the
project's own, empty for a line on disk), `draft-out`, `draft-dropped`, `no-longer-managed` (path; a `keep` file the
lock no longer names after the draft: after its `draft-file` in `draft show`, after every file's records in `apply`
of the draft; TSK-172); `apply` of the draft adds no other: `draft` and the setup's records, the `clash` records,
then an update's (`draft_apply_plan`, `plan::update_files`; no `plan` record, TSK-170); every review of a project's
templates (`apply`, the draft's apply, `draft show` and `--out`, `update`, `unapply --template`) adds `clash`, as
`status` prints it, in the place `clash-warning.md` names;
`template release` adds `release` (template, version, the latest version before it, plan identifier, number of changes
that can run code), a `release-file` per file it changes (`manifest` or `fragment`, path, `create`, `modify` or `remove`,
`executable`, `plain` or `cleared`; `template.toml` first, each followed by its `mark`s) and `released` last (template,
version, commit); the file words come from `ReleaseChange::name` and `porcelain/mode.rs`, which every review's mode
field shares (`porcelain/release.rs`);
`library status` adds `library-warning` (a word, the template, then fields by word: `unversioned` the latest version
and `edited` or `newer-links`; `links-older` the template linked, the version linked, its latest; `unreadable` the
message, escaped once, `escaping.md`) and `show` ends with a `version` per release (template, version, commit, release
time in seconds), the latest first (`porcelain/versions.rs`);
`serve` adds `serving` (address with the token, port, token; TSK-047), the only line `serve` prints on stdout besides
`library`. Later commands add kinds; existing kinds keep their fields.

- A field that classifies holds a fixed word from a `match`, never a `Display` sentence (which may be reworded):
  change kinds, `mark` reasons and `warning` kinds (TSK-037), the `working-tree` states, the `library-warning` words (`words.rs`). The `outcome` words come
  from `Ending::word` in `commands/update/all/summary.rs`, a `match` too.
- A trailing field is how a record grows (TSK-166): `file` gives a file's templates after the third field, which
  stays the first one, so a project with one template prints 0.6's records. The own layer is `.` there, last
  (alone for a file only it writes), as in the lock.
- An up-to-date `update` prints `up-to-date` (one per template), then a `conflict` per file still conflicted, as the
  human output names them (TSK-016; before, scripts had to ask `status`), then the `clash` records
  (`porcelain::up_to_date_plan`).
- `update --all` prints each project's records after its `project` record (a skipped project has none), and the
  `outcome`s last, one per registered project in path order.

Tests: `porcelain/tests.rs`, `porcelain/release/tests.rs`, `porcelain/plan/tests.rs`, `porcelain/authored/tests.rs`.
