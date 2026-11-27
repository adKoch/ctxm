# compare-r2-nits
Proposed by: inspector, task `AD-REQ-009-B3-compare-setups` (AD-B4 inspection r2, 2026-11-27; placed by main). Library.

Nits 1, 2, 3, 5, 6 of `ctxm/tmp/AD-REQ-009-B3-compare-setups/inspection-r2.md`: `rollup_fact`'s jq failure blamed on
the file; `output.test.sh`'s scan through `$(<file)` misses NUL, unreadable entries and dotfiles; the `chmod 000` test
fails under root with no guard or note; `--help` into `/dev/full` names the comparison, and exit 1 promises nothing on
stdout after a part-way write; `joined_modules … 2>/dev/null` hides `module_file`'s die line.
