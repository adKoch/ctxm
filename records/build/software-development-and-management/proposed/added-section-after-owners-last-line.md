---
id:
title: "A template's new section conflicts with the owner's line at the end of the last section"
status: proposed
requirement: REQ-009
release:
milestone:
branch:
depends_on: []
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-154 worker
approved_by:
---
## Goal
Seen while writing TSK-154's e2e test: the project has template `a` applied, so CLAUDE.md is `# A\n\nFrom a.\n`. The
owner adds a line at the end of that last section (`My own line.`), then applies `b`, which adds a `# B` section to
CLAUDE.md. The plan leaves CLAUDE.md conflicted, and `ctxm apply b` exits 2. The 3-way merge sees two insertions at
the same place, the end of the file. The same happens when a template's update adds a section after the owner's
last line.

Appending to the last section and adding a template that brings its own section are both common. REQ-009 §4's first
scenario expects the other template's parts and the owner's edits to be kept. An owner whose edit sits in a section
of its own, or earlier in the file, gets a clean merge (TSK-154's tests). Whether the Markdown merge should place a
new section after the owner's added lines, with no conflict, is a behaviour change, so the owner should decide.

## Acceptance criteria
```gherkin
Scenario: a new section after the owner's last line
  Given CLAUDE.md "# A\n\nFrom a.\n" managed by template a, and the owner's line added at its end
  When template b, adding a "# B" section to CLAUDE.md, is applied
  Then (owner to decide) CLAUDE.md keeps the owner's line and gains the B section without a conflict, or the
    conflict stays as now
```

## Testing notes
- Reproduce with `ApplySandbox` as in `tests/e2e/tests/cli_apply_adds.rs`, editing the end of the last section.
