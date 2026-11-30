# 7E r2 nits
Proposed by: inspector, task `REQ-010-7E-cli-test-nits` r2 (0 blocking).

Main: the two wiki pages outside the scope list are accepted (they settle the inspector's own Docs lines). Nit 4 goes into T-1's brief.
- `crates/cli/src/usage/command_path.rs:100-101`: the comment's first clause is still too broad
- `command_path.rs:101-103`, `usage-line.md:15-18`, `usage/tests.rs:124-126`: an empty `-C` value (`ctxm -C "" --help show`) may be a fourth kind; the saved test has no line for it
- `usage/tests.rs:9-18, 146-149`: the new test does not show its six lines are refused (a help answer is an `Err` too)
- `tests/e2e/tests/cli_config_files.rs:67, 83, 100`: the pinned lines end in the C library's words; the released binary is static musl, which may word the loop error differently
- "as 0.8.0 does" in a code comment, a `catches:` line and a wiki page (clean-code 16)
