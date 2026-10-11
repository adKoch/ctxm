---
id: TSK-nnn
title: One "start of the next line" helper in the Markdown handler
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch: task/TSK-nnn-markdown-after-line-once
depends_on: [TSK-008]
scope: [crates/core/src/markdown/outline.rs, crates/core/src/markdown/lines.rs]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-008 reviewer]
approved_by:
---
## Must read

## Goal
The Markdown handler finds "the text after the line an offset is on" in one place (clean-code rule 17). After TSK-008
there are two private functions named `after_line`: `outline.rs` (returns an offset; keeps an offset already at a line
start) and `lines.rs` (returns the rest of the text). Same name, different signatures and slightly different
behaviour, so a reader cannot tell which one a call means and a fix to one misses the other.

## Acceptance criteria
```gherkin
Scenario: one helper for the start of the next line
  When a reader looks for the function that finds the start of the next line in crates/core/src/markdown/
  Then there is one such function, used by both the outline and front-matter stripping
  And all Markdown unit tests and golden vectors pass unchanged
```

## Constraints
- No change in behaviour.

## Out of scope
- Any other Markdown clean-up.

## Testing notes
`scripts/check.sh`; existing unit tests and vectors cover both callers.

## Release notes
None (internal clean-up).
