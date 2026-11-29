# hidden-characters-nbsp

Proposed by: inspector, task v0.8-T5-defects (inspection r2).

Proposed: add U+00A0 to what `scripts/check-hidden-characters.sh` refuses, at least under `scripts/` and the test folders. A raw NBSP reads as a space and changes what a check compares (finding 4), and the script's own rule already says such characters are written as escapes. It changes a check for the whole tree, so it is outside this item.
