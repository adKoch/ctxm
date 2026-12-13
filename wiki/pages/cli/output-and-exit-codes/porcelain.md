---
covers: [crates/cli/src/porcelain.rs, crates/cli/src/porcelain/**, docs/cli.md]
reviewed: 2026-12-13
---
# Porcelain records

Split from `README.md` (TSK-016). The rules (ADR-014) are there; the format for users is
`docs/cli.md` (`--porcelain` format), which lists every record and its fields.

## Layout (`crates/cli/src/porcelain.rs`)
Tab-separated records whose first field is the kind; every field goes through `record`, which escapes it with the
core's `escaped`. Split by what the records describe, so no file passes the 200-line limit (TSK-016, from the
TSK-035 review):
- `porcelain.rs`: `record`, and the records of `show`, `templates`, `status`, `resolve`, `library`, `serving`,
  `applied`, `up-to-date`, `unapplied` (with `TemplateLeft`: the instance's files still managed, still listed or not).
  Preset instances emit canonical `template(p1,p2)` labels in `<name>` / `<template>` / `<source>` fields while plain
  templates emit `template`, staying byte-compatible; re-exports the rest.
- `porcelain/plan.rs`: a review's records, `apply_plan`, `update_plan` and `unapply_plan` (`plan`, `change`,
  `conflict`, `mark`, `warning`, `kept`) through a private `FileFacts`, and `marks`/`update_marks`/`unapply_marks`,
  which the reviews share.
- The fixed words of classifying fields are the core's (`crates/core/src/words.rs` and `words/`, TSK-047): `name()` on
  `ChangeKind`,
  `UpdateChange`, `UnapplyChange`, `KeptReason`, `CodeRisk`, `WarningKind`, `ReleaseChange`, `LibraryWarning` and
  `ChangeSinceLatest`. The API's enums use the same methods, so the UI and the CLI cannot disagree; a new word goes into
  `docs/api/openapi.yaml` too.
- `porcelain/draft.rs`: `draft`'s records (TSK-161), `no-longer-managed`, and the human wording and test of a file left
  behind (`KEPT_UNMANAGED`, `kept_unmanaged`, `kept_unmanaged_after`, re-exported); the source field of
  `draft-file`/`draft-line` comes from `commands/draft/lines.rs` (`Origin::source`).
- `porcelain/projects.rs`: `update --all`'s `project`, `working-tree` and `outcome`.
- `porcelain/release.rs`: `template release`'s `release`, `release-file` and `released`; `file_path` and `released_mode`
  are the human review's too (`commands/template/release/review.rs`), so the two cannot disagree. `porcelain/mode.rs`:
  `FileMode` (`plain`, `executable`, `cleared`), the one word for a file's executable mark in every review.
- `porcelain/versions.rs`: `library-warning` (`library status`), the `version` records `show` ends with, and the
  project's `version-warning` and `clash` records (`ctxm status` and every review, `clash-warning.md`).
- `porcelain/authored.rs`: `template new`/`add`'s `stored`, and one entry's `added` with its `mark`s from `Added`
  (`commands/template/stored.rs` builds one per appended entry from the plan; TSK-092). `added` returns no
  `stored`: the caller prints it once, after every entry (TSK-114). The human `!! CAN RUN CODE` line under the
  added file is the apply review's `code_mark` (`commands/apply/review.rs`), so the wording cannot drift.

## Kinds
The kinds and the rules for their fields: `porcelain-kinds.md`.

Tests: `porcelain/tests.rs`, `porcelain/plan/tests.rs`, `porcelain/authored/tests.rs`, `porcelain/release/tests.rs`.
