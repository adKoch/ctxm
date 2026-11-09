---
id: TSK-114
title: "CLI: porcelain::added ends with the stored record; the wiki's porcelain and merge-type pages predate folder add"
status: completed
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-114-porcelain-added-without-stored
depends_on: [TSK-109]
scope: [crates/cli/src/porcelain/authored.rs, crates/cli/src/porcelain/authored/tests.rs, crates/cli/src/commands/template/stored.rs, wiki/pages/cli/porcelain.md, wiki/pages/core/formats/merge-types.md]
wiki:
  - wiki/pages/cli/output-and-exit-codes.md   # the porcelain records and the exit code of a refusal
  - wiki/pages/core/library/writes/authoring-plan.md   # AuthorPlan entries in request order, what the added records read
  - wiki/pages/core/library/writes/authoring.md   # plan_template_edit, the code marks the records print
  - wiki/pages/core/formats/README.md   # which handler owns which default, for the third-caller line
  - wiki/pages/testing/e2e.md   # the CLI e2e tests that pin the porcelain output
  - wiki/pages/development/wiki-pages.md   # editing a page: summary line, 600 words, 120 columns
rounds: { review: 1/3, defect: 0/3 }
found_by: TSK-109 worker
approved_by: standing approval (correction, Leader triage 2026-11-09)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/porcelain.md   # the fixed words and records the task corrects (a page it edits)
- wiki/pages/cli/template-command.md   # closest model: how add prints added, mark and stored (TSK-109)
[worker, reviewer]
- wiki/pages/core/formats/merge-types.md   # the callers of the format default rules, a page it edits

## Goal
After TSK-109, `template add <folder>` prints several `added` records (each with its `mark`s) and one `stored`.
`porcelain/authored.rs::added` (outside TSK-109's scope) returns an entry's records **and** the `stored` record, so
`commands/template/stored.rs` pops that last line for each entry and adds `stored` once: it relies on the order of
another module's output. Two wiki pages outside the scope also describe the state before:
- `wiki/pages/cli/porcelain.md` says `template add` adds "`added` (and `mark` ...)", as for one entry.
- `wiki/pages/core/formats/merge-types.md` lists the callers of the format rules; `apply/format.rs::default_merge_type`
  now has a third one, `AuthoredFile::format_merge_type` (`library/author/format_default.rs`), so a change to a
  format's default changes what a folder add writes too.

Behaviour stays the same.

## Acceptance criteria
```gherkin
Scenario: one entry's records without the stored one
  When template add prints a folder's records with --porcelain
  Then the output is unchanged, the entry records come from a porcelain function that does not add stored, and the two pages describe one added per entry and the third caller; scripts/check.sh passes
```

## Log
- 2026-11-09: triaged by the Leader from proposed/porcelain-added-holds-stored.md (correction, behaviour unchanged, standing approval). Librarian references before dispatch.
- 2026-11-09: librarian batch c67b4a2 set wiki: and Must read. Dispatched to worker (worktree), beside TSK-113 (no shared code).
- 2026-11-09: worker submission 28b4e4a; to the reviewer (round 1/3).
  Wiki: must-read wiki/pages/cli/porcelain.md — `porcelain/authored.rs` holds `template new`/`add`'s `stored` and the `added`+`mark` records built from `Added` by `commands/template/stored.rs`
  Wiki: must-read wiki/pages/cli/template-command.md — a folder add prints each new entry's code marks, then one `Changed template` line (porcelain: `added` + `mark`s per entry, one `stored`)
  Wiki: must-read wiki/pages/core/formats/merge-types.md — "One rule, two callers" lists check_merge_type's callers (`apply/targets.rs`, `library/author/supported.rs`); the "With no merge type" column is the format default
  Wiki: updated wiki/pages/cli/porcelain.md, wiki/pages/core/formats/merge-types.md
  Wiki: saved ~5 min (wiki/pages/cli/template-command.md)
- 2026-11-09: review round 1/3 PASS (nitpick: merge-types.md "for an existing target" — the default applies to any target whose entry sets none → librarian's next batch). Merged into main.
  Wiki: must-read wiki/pages/cli/porcelain.md — `porcelain/authored.rs` holds `template new`/`add`'s `stored` and the `added`+`mark` records built from `Added` by `commands/template/stored.rs`
  Wiki: must-read wiki/pages/cli/template-command.md — a folder add prints each entry's `added` with its `mark`s, then one `stored` (the order I checked `print_added` against)
  Wiki: must-read wiki/pages/core/formats/merge-types.md — "One rule, two callers" covers `check_merge_type`; the "With no merge type" column is `default_merge_type`, which the new section names
  Wiki: read wiki/pages/cli/porcelain.md, wiki/pages/core/formats/merge-types.md
  Wiki: saved ~3 min (wiki/pages/core/formats/merge-types.md)
