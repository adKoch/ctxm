# library-hidden-characters-lint
Proposed by: problem-solver, task `AD-REQ-009-B3-compare-setups` (fix round 1, 2026-11-27). Library.

Proposed: a library-wide lint step that refuses non-ASCII control and bidi characters in every script and test
(`scripts/lib/steps/lint.sh`). B3's files are now guarded by `output.test.sh`, but the same defect could enter any
other library file. This is outside B3's scope.

Also (inspector, AD-B4 r2): the shared scan reads bytes rather than going through `$(<file)`, so NUL is caught, and
covers dotfiles and subfolders; `output.test.sh` would keep only B3's file list.
