---
id:
title: Appending to a CRLF file without a final line break mixes line endings
status: proposed
requirement: REQ-001
release: 0.1
scope: [crates/core/src/text/**, tests/vectors/text/**, wiki/pages/core/formats/text-and-whole-file.md]
found_by: [TSK-002 reviewer]
approved_by:
---
## Goal
A text file keeps one line-ending style after a fragment is appended or prepended: today the join always inserts
`\n`, so a CRLF file with no final line break ends up with mixed endings (`crates/core/src/text/mod.rs`, join).
Also: the helper that strips line endings is named as a noun (`content`), against clean-code rule 9.
