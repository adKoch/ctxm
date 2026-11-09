---
id: TSK-114
title: "CLI: porcelain::added ends with the stored record; the wiki's porcelain and merge-type pages predate folder add"
status: submitted
requirement: REQ-005
release: 0.5
milestone: 2
branch: task/TSK-114-porcelain-added-without-stored
depends_on: [TSK-109]
scope: [crates/cli/src/porcelain/authored.rs, crates/cli/src/porcelain/authored/tests.rs, crates/cli/src/commands/template/stored.rs, wiki/pages/cli/porcelain.md, wiki/pages/core/formats/merge-types.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-109 worker
approved_by: standing approval (correction, Leader triage 2026-11-09)
---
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
