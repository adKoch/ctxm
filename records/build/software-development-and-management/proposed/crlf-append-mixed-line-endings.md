---
id:
title: Text and Markdown handlers can leave CRLF files with mixed line endings
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/core/src/text/**, crates/core/src/markdown/**, tests/vectors/text/**, tests/vectors/markdown/**, wiki/pages/core/formats/text-and-whole-file.md, wiki/pages/core/formats/markdown.md]
found_by: [TSK-002 reviewer, milestone-1 tester]
approved_by:
---
## Goal
A text file keeps one line-ending style after a fragment is appended or prepended: today the join always inserts
`\n`, so a CRLF file with no final line break ends up with mixed endings (`crates/core/src/text/mod.rs`, join).
Also: the helper that strips line endings is named as a noun (`content`), against clean-code rule 9.

Also (milestone 1 test): an LF fragment section-merged into a CRLF Markdown file inserts LF lines, so the file
ends up mixed. TOML already restores the file's line ending; text and Markdown should follow the file too.
