# 7E r1 proposals
Proposed by: inspector, task `REQ-010-7E-cli-test-nits` r1.

- Move `OLD_CONFIG` and `configured_home` into `ctxm_e2e` (`tests/e2e/src`): two test files now hold the same copy.
- Decide the fate of the walk's `--name value` arm and of a leaf's own options in `options_of` (`crates/cli/src/usage/command_path.rs:98-99, 147`): no hint depends on them and no saved case reaches them.
- Add lines with a help or version flag after a passed-but-refused word (`- --help show x`, `-C --nope --help show x`, `draft - --help show`) to the usage-hint probe or saved cases. Main: the saved cases go into 7E's fix round.
- Docs: `wiki/pages/cli/library-commands/config-library.md:27-28` (name `cli_config_files.rs`); `wiki/pages/testing/e2e/sandboxes.md` (more files keep refusal helpers).
