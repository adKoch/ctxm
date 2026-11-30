---
covers: [crates/cli/src/commands/template/release/review.rs, crates/cli/src/commands/template/release/question.rs, crates/cli/src/porcelain/release.rs, crates/cli/src/porcelain/release/**, crates/cli/src/porcelain/mode.rs, tests/e2e/tests/cli_template_release_marks.rs]
reviewed: 2026-11-27
---
# The review and the records of `ctxm template release`

How the release names a file, marks its executable bit and what can run code, and what it reads from the library.

## The review and the records
- A file is named `template.toml` or by its fragment path, relative to `local/fragments/` (as `added`). The record's
  `manifest` or `fragment` field keeps a fragment named `template.toml` apart; the CLI never builds a library path, the
  layout being the adapter's.
- `released_mode` (`porcelain/release.rs`) decides, as a `FileMode` (`porcelain/mode.rs`, the words every review's
  records share), `executable`, `plain` or `cleared` once, for the record and for the human `(EXECUTABLE)` and
  `(EXECUTABLE BIT REMOVED)`: a mark that changes alone leaves the content's diff empty.
- What can run code is marked by the core (`release_plan/marks.rs`, `ReviewedFile::marks`), from apply's `risks_of` at
  each target an entry lands a file: a fragment file for every entry that lands it, a folder fragment's files each on
  its own path, and `template.toml` for every entry it adds or changes (an unchanged fragment retargeted at `.envrc` is
  not in the review, so its mark goes there). Only created and modified files are marked. The review prints apply's
  `!! CAN RUN CODE: <reasons>` line and count, the `d` diff the line above the file's diff, and porcelain
  `mark <target> <reason>`; the `release` record ends with the count.
- The question, `Release <name>@<version>? [y/N/d=show diff]`, is `release/question.rs`: it asks through the shared
  `confirmation::asked` (`commands/confirmation.rs`), which holds the answers, with the release's words and its own diff
  (apply's diff is bound to a project file's `ReviewedFile`).

## What it reads
- The library's committed content only: an edit that is not committed, a fragment or an untracked fragment file too, is
  neither reviewed nor released and no word says it is left out; an
  uncommitted `template.toml` of the template is refused by the store, after the question.
- A name the library cannot use is known only to the store: a dry run shows the review, and the refusal comes after the
  `y`.
- A stdout that is not open at all (descriptor 1 closed, as after `>&-`, unlike a closed pipe) is refused before the
  plan unless `--yes <id>` is given (`crate::reviewed_run`, `ReviewedRun::Asked`), as `apply` is: one
  `error: stdout is not open` line, nothing written.

