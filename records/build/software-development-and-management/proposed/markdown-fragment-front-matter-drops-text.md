---
id:
title: A Markdown fragment that starts with a horizontal rule loses its preamble silently
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/core/src/markdown/lines.rs, crates/core/src/markdown/tests.rs, tests/vectors/markdown/**, wiki/pages/core/formats/markdown.md]
found_by: [TSK-003 reviewer]
approved_by:
---
## Goal
Only real front matter is dropped from a fragment. Today the hand-written scan in `strip_front_matter` treats
`---`, a blank line, text, `---` as front matter, though the Markdown parser reads it as a horizontal rule: fragment
`---\n\npreamble text\n\n---\n\n## B\n` loses "preamble text" without a warning (P1: never lose the user's work).
The parser's own front-matter event would avoid repeating its rule.
