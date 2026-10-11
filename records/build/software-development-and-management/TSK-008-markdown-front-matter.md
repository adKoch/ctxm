---
id: TSK-008
title: Only real front matter is dropped from a Markdown fragment
status: completed
requirement: REQ-001
release: 0.1
milestone: 2
branch: task/TSK-008-markdown-front-matter
depends_on: [TSK-005]
scope: [crates/core/src/markdown/lines.rs, crates/core/src/markdown/mod.rs (the `mod tests` line only), crates/core/src/markdown/tests.rs, crates/core/src/markdown/tests/**, tests/vectors/markdown/**, wiki/pages/core/formats/markdown.md, wiki/pages/core/formats/handler-pitfalls.md]
wiki:
  - wiki/pages/development/golden-vectors.md   # layout of the two new vectors
  - wiki/pages/development/rust-workspace.md   # clean-code rule 17 and the file-size limit behind the test split
  - wiki/pages/core/library/templates.md   # what a fragment is and how markdown-merge is chosen
rounds: { review: 1/3, defect: 0/3 }
found_by: [TSK-003 reviewer]
approved_by: adam koc (chat, 2026-10-11 — "yes to all three"; proposed markdown-fragment-front-matter-drops-text)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/formats/markdown.md   # how front matter is skipped today; the page this task edits
- wiki/pages/core/formats/handler-pitfalls.md   # fragment front matter is an edge shape every handler must survive

## Goal
A Markdown fragment loses nothing but real YAML front matter: text after a leading horizontal rule is kept
(REQ-001 P1). The Markdown unit tests are split by topic so the next tasks can add tests without crossing the
file-size limit.

## Acceptance criteria
```gherkin
Scenario: real front matter in a fragment is dropped
  Given a fragment starting with "---", "title: x", "---" and then "## B"
  When it is combined with markdown-merge
  Then the front matter is not written and "## B" is merged

Scenario: a leading horizontal rule is not front matter
  Given a fragment "---", blank line, "preamble text", blank line, "---", blank line, "## B"
  When it is combined with markdown-merge
  Then "preamble text" is written to the file and nothing is dropped

Scenario: front matter detection matches the Markdown parser
  Given any fragment
  When ctxm decides whether it starts with front matter
  Then it decides exactly as the Markdown parser in use recognises a front-matter block

Scenario: the Markdown unit tests are split by topic
  When a worker adds a Markdown unit test
  Then it goes into a topic file under crates/core/src/markdown/tests/, each file within the 200-line limit, and no existing test is lost or weakened
```

## Constraints
- Use the parser's own front-matter recognition instead of a hand-written scan (clean-code rule 17).
- Golden vectors for both front-matter scenarios.
- The test split is a pure move: same tests, same assertions.

## Out of scope
- Merging front matter; line endings (TSK-006); invalid content (TSK-007).

## Testing notes
Compare the test count before and after the split; the reviewer's reproduction is the second scenario.

## Release notes
A Markdown fragment that starts with a horizontal rule keeps its text.

## Log
- 2026-10-11: created by the Leader from proposed/markdown-fragment-front-matter-drops-text.md (owner: "yes to all three"). Milestone 2, wave 3 (alone: it splits markdown/tests.rs).
- 2026-10-11: librarian references batch 309ceb8 set `wiki:` and Must read.
- 2026-10-11: dispatched to worker (worktree), branch task/TSK-008-markdown-front-matter (wave 3, alone).
- 2026-10-11: submission c8b51ac on task/TSK-008-markdown-front-matter. Worker's lines:
  Wiki: must-read wiki/pages/core/formats/markdown.md — fragment front matter was dropped by a hand-written `---` scan (now replaced by the parser) and the outline already used `ENABLE_YAML_STYLE_METADATA_BLOCKS`
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — "a fragment with front matter" is a listed edge shape every handler must survive
  Wiki: also used wiki/pages/development/golden-vectors.md (case layout: operation, existing, fragment, expected), wiki/pages/development/rust-workspace.md, wiki/pages/development/working-in-worktrees.md
  Wiki: updated wiki/pages/core/formats/markdown.md (what counts as front matter, leading rule kept), wiki/pages/core/formats/handler-pitfalls.md (ask the parser, not a scan)
  Wiki: saved ~5 min (golden-vectors.md) | cost ~2 min (finding that the whole `scripts/*.sh` run needs one command per call)
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (test split verified byte-identical; detection probed on 11 shapes. Non-blocking: wiki wording "at the start (blank lines before it allowed)"; duplicate `after_line` helper → proposed markdown-after-line-twice). Reviewer's lines:
  Wiki: must-read wiki/pages/core/formats/markdown.md — front matter is skipped, not merged, and the outline already parses with ENABLE_YAML_STYLE_METADATA_BLOCKS after skipping a BOM. strip_front_matter now does the same.
  Wiki: must-read wiki/pages/core/formats/handler-pitfalls.md — "a fragment with front matter", a BOM and CRLF are edge shapes every handler must survive. I probed all three.
  Wiki: also used wiki/pages/development/working-in-worktrees.md (probe crate recipe and the shapes worth probing), wiki/pages/development/golden-vectors.md (vector layout)
  Wiki: saved ~5 min (working-in-worktrees.md probe crate recipe) | cost ~2 min (no python3 on the host; compared the test bodies with awk instead)
  Proposed: records/build/software-development-and-management/proposed/markdown-after-line-twice.md
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
