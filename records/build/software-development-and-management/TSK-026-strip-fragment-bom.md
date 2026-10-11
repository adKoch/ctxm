---
id: TSK-026
title: A fragment's own byte-order mark never reaches the file
status: working
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-026-strip-fragment-bom
depends_on: [TSK-024]
scope: [crates/core/src/markdown/**, crates/core/src/text/**, tests/vectors/markdown/**, tests/vectors/text/**, wiki/pages/core/formats/**, wiki/pages/testing/probe-matrices.md]
wiki:
  - wiki/pages/core/formats/text-and-whole-file.md   # the text handler's append, prepend and append-unique, which must drop the BOM too
  - wiki/pages/core/formats/toml.md   # a BOM in TOML is rejected by the parser; keep that and say so
  - wiki/pages/core/formats/markdown/README.md   # sections, front matter and the matching the BOM change must not disturb
  - wiki/pages/development/golden-vectors.md   # vector layout for the new cases
  - wiki/pages/testing/golden-vectors.md   # how vectors are checked
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-024 reviewer]
approved_by: adam koc (chat, 2026-10-11 — "all sound good", ADR-014 decision 6; proposed markdown-fragment-bom-copied-into-file)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/markdown/merge-and-replace.md   # closest model (TSK-024): spacing and BOM of inserted text; ADR-014 rule lines
- wiki/pages/core/formats/handler-pitfalls.md   # line endings and BOM, edge shapes every handler must survive
- wiki/pages/testing/probe-matrices.md   # the BOM shapes to probe

## Goal
A leading byte-order mark in a fragment is an encoding marker, not content: it is stripped before merging, so it can
never land in the middle of a file and break the heading after it (ADR-014). The file's own BOM stays first.

## Acceptance criteria
```gherkin
Scenario: a fragment's BOM does not reach the middle of a Markdown file
  Given the file "# T\n" and the fragment "\u{feff}## A\ny\n"
  When they are combined with markdown-merge
  Then the result is "# T\n\n## A\ny\n" and "## A" is a heading on the next parse

Scenario: a fragment that is only a BOM adds nothing
  Given the file "# T\n" and the fragment "\u{feff}"
  When they are combined with markdown-merge or markdown-replace
  Then the file is unchanged

Scenario: the file's own BOM stays first
  Given a file starting with a BOM and a fragment starting with a BOM
  When they are combined
  Then the result starts with exactly one BOM

Scenario: plain-text appends drop the fragment's BOM too
  Given a text file and a fragment starting with a BOM
  When they are combined with append, prepend or append-unique
  Then no BOM appears after the start of the result
```

## Constraints
- `replace` keeps the fragment's bytes exactly (a BOM included), as today; whole-file handling is unchanged.
- Golden vectors for every scenario; every existing vector passes unchanged.

## Out of scope
- TOML (a BOM in TOML is rejected by the parser today — keep that and say so in the wiki); other encodings.

## Testing notes
The probe matrix lists BOM shapes; check with `od -c`.

## Release notes
A fragment saved with a byte-order mark no longer breaks headings in your files.

## Log
- 2026-10-11: created by the Leader from proposed/markdown-fragment-bom-copied-into-file.md (owner: ADR-014). Milestone 3.
- 2026-10-11: librarian batch 1dc7dbd set `wiki:` and Must read. Dispatched to worker (worktree), wave 1 in parallel.
- 2026-10-11: submission 375c699 on task/TSK-026-strip-fragment-bom. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/markdown/merge-and-replace.md — the ADR-014 rule lines say a fragment's leading BOM is stripped and the file's own BOM stays first, and that a fragment empty in substance leaves the file byte-identical.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — a fragment starting with a BOM must never reach the middle of the file, and a merge that adds nothing returns the file byte for byte.
  Wiki: must-read wiki/pages/testing/probe-matrices.md — the line-ending and BOM file/fragment matrix gave the BOM shapes I used for the vectors.
  Wiki: also used wiki/pages/development/golden-vectors.md (case layout), wiki/pages/development/working-in-worktrees.md, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/toml.md
  Wiki: updated wiki/pages/core/formats/markdown/merge-and-replace.md, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/toml.md, wiki/pages/testing/probe-matrices.md
  Wiki: saved ~5 min (merge-and-replace.md) | cost ~3 min (finding that the e2e test pins the `prepend` BOM behaviour)
- 2026-10-11: dispatched to reviewer, review round 1. Leader note to the reviewer: text `prepend` onto a BOM file leaves the file's BOM mid-result — check against scenario 3 ("the result starts with exactly one BOM").
