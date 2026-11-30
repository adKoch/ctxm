---
covers: [crates/cli/src/config.rs, crates/cli/src/config/**, crates/cli/src/replacement.rs, crates/cli/src/commands/config/**]
reviewed: 2026-11-30
---
# `ctxm config library`: what it writes and what it refuses

How `config::write_library` stores the library path in `~/.config/ctxm/config.toml` and replaces the file; the user's
description is `docs/cli.md` (`ctxm config library`), the lookup order `README.md`.

- A relative `<path>` is made absolute against the directory after `-C` (`ctxm -C sub config library ./lib` stores
  `<cwd>/sub/lib`), unlike `CTXM_LIBRARY`, which is read before `-C`; a `..` is kept as written. The file holds
  absolute paths only.
- The file is replaced all or nothing where its content lives (`replacement.rs`): through a symbolic link, or a chain
  of up to 40 (`MAXSYMLINKS`, as many as Linux follows) the file at the end is replaced and the links stay. A dangling
  link is written through, never replaced by a file of its own. The kernel counts every link on the path, a linked
  folder above the file included, so a path may be refused with fewer than 40 links in the chain.
- A hard-linked file is replaced under this name only; its other names keep the old content.
- **Refused**, exit 1, one `error:` line and nothing written: a file that exists and cannot be opened for writing
  (read-only, or another user's without write permission), a folder this user cannot write (the new text goes beside
  the file first), a link into a missing folder, a loop or a chain of more than 40, a file that is not TOML, a
  `library` that is a table, a path that is not UTF-8. A broken config file is never overwritten. Something already at
  the staged path `<file>.<pid>.new` (a left-over, or a planted file, link or folder) is refused and kept
  (`ReplaceError::StagedPathTaken`, `staged_path_taken`): "something is already at its staged path …, which was left
  as it was; the config file is unchanged. Run the command again"; `replace` removes only a staged file it created.
- Other keys and comments stay, also a comment after the value; CRLF is kept only in a file that uses CRLF throughout.

Tests: `crates/cli/src/config/tests.rs` (`tests/staged.rs`: the escaped refusal), `crates/cli/src/replacement/tests.rs`,
`tests/e2e/tests/cli_library.rs`, `tests/e2e/tests/cli_config_staged_refusals.rs` (planted through `planted_run.rs`),
`tests/e2e/tests/cli_config_files.rs` (read-only, link and hard-link cases through the binary). The two read-only
tests (`tests/files.rs` and `cli_config_files.rs`) return early and check nothing when run as root, who may write a
read-only file; their note shows only with `-- --nocapture`.
