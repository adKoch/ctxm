---
covers: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, docs/cli.md]
reviewed: 2026-10-12
---
# Porcelain records

Split from `output-and-exit-codes.md` (TSK-016). The rules (ADR-014) are there; the format for users is
`docs/cli.md` (`--porcelain` format), which lists every record and its fields.

## Layout (`crates/cli/src/porcelain.rs`)
Tab-separated records whose first field is the kind; every field goes through `record`, which escapes it with the
core's `escaped`. Split by what the records describe, so no file passes the 200-line limit (TSK-016, from the
TSK-035 review):
- `porcelain.rs`: `record`, and the records of `show`, `templates`, `status`, `resolve`, `library`, `applied`,
  `up-to-date`, `unapplied` (with `TemplateLeft`: the template's files still managed, still listed or not);
  re-exports the rest.
- `porcelain/plan.rs`: a review's records, `apply_plan`, `update_plan` and `unapply_plan` (`plan`, `change`,
  `conflict`, `mark`, `warning`, `kept`) through a private `FileFacts`, and `marks`/`update_marks`/`unapply_marks`,
  which the reviews share.
- `porcelain/words.rs`: the fixed words of classifying fields (`change_name`, `update_change_name`,
  `unapply_change_name`, `kept_reason_name`, `risk_name`, `warning_name`).
- `porcelain/projects.rs`: `update --all`'s `project`, `working-tree` and `outcome`.

## Kinds
`library`, `template`, `entry`, `variable`; `status` adds `applied` and `file`; `apply` adds `plan`, `change`,
`mark`, `warning`; `resolve` adds `resolved`; `update` adds `conflict`, `up-to-date`; `update --all` adds `project`,
`working-tree`, `outcome`; `unapply` adds `kept`, `unapplied`. Later commands add kinds; existing kinds keep
their fields.

- A field that classifies holds a fixed word from a `match`, never a `Display` sentence (which may be reworded):
  change kinds, `mark` reasons and `warning` kinds (TSK-037), the `working-tree` states. The `outcome` words come
  from `Ending::word` in `commands/update/all/summary.rs`, a `match` too.
- An up-to-date `update` prints `up-to-date` and then a `conflict` per file still conflicted, as the human output
  names them (TSK-016); before, scripts had to ask `status`.
- `update --all` prints each project's records after its `project` record (a skipped project has none), and the
  `outcome`s last, one per registered project in path order.

Tests: `porcelain/tests.rs`, `porcelain/plan/tests.rs`.
