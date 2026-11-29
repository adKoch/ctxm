---
covers: [crates/cli/**, docs/**]
reviewed: 2026-11-29
---
# Library location and configuration

Approved design (ADR-014); built in TSK-027 (`crates/cli/src/location.rs`, `config.rs`, `commands/library.rs`).

## Where the library is
The library is a git repository (`../../core/library/storage-and-pins.md`). The CLI finds it in this order, first match
wins, and says which one it used (a note on stderr; with `--porcelain` a `library` record on stdout):
1. the `CTXM_LIBRARY` environment variable (origin `environment`);
2. otherwise the path stored by `ctxm config library <path>` in `~/.config/ctxm/config.toml` (`config`);
3. otherwise the default, `~/.local/share/ctxm/library` (`default`).

- **Rule (ADR-014):** the library is a git repository, default `~/.local/share/ctxm/library`, overridden by the config
  file's path (`ctxm config library <path>`), and both overridden by `CTXM_LIBRARY` (environment > config > default).
- **Rule (ADR-014):** `ctxm library init` creates the library with the `local/` layout and a first commit.

- `XDG_DATA_HOME` / `XDG_CONFIG_HOME` replace `~/.local/share` / `~/.config` when set to an absolute path; HOME and
  the XDG variables are read once into `Environment`, so tests point them at temporary folders. Empty variables count
  as unset. With no HOME and no XDG directory the default is an error naming what to set.
- `ctxm config library <path>` stores the path made absolute and keeps other keys and comments of the file (it edits
with `toml_edit`); the file is replaced whole (`replacement.rs`, as the registry), at the end of a link chain,
  permissions
  kept: `config-library.md`. Without a path it prints the stored one.
- `library init` calls `GitLibrary::create` (`crates/library-git/src/create.rs`; the CLI uses `git2` itself only to
  read a project's git status for `update --all`): it
  makes the folder if needed, `git init`, a `.gitkeep` in `local/templates/` and `local/fragments/` (git keeps no
  empty folders) and one commit, with the user's git identity or `ctxm <ctxm@localhost>`. It refuses when the
  location exists and is not an empty folder (so a second run refuses), before changing anything; an unreadable folder
  reports the I/O error itself, and a file in the way (the location or a parent) is named. If a later step fails it
  removes what this call created and nothing else; "existed before" is decided with `lstat`, so a symlink (even a
  dangling one, which is refused at the location) is never removed.
- A relative `CTXM_LIBRARY` is made absolute when the environment is read, before `-C` moves the directory; the config
  file holds absolute paths only (empty counts as unset, relative is an error naming the file).
- `-C <dir>` changes the process's directory first (as `git -C`), so relative paths after it are relative to `<dir>`.

## Where a project's history is
`<project>/.ctxm/` (`../../core/history/ctxm-folder/README.md`).
- **Rule (ADR-014):** ctxm never edits `.gitignore`; committing `.ctxm/` is the user's choice (ADR-004).

## Where the registry is
`~/.local/share/ctxm/registry.toml` (`XDG_DATA_HOME` replaces `~/.local/share`), beside the default library and
never inside one (`Environment::registry_file`; `../../core/history/registry.md`). With no HOME and no absolute
`XDG_DATA_HOME`, `apply` and `update --all` fail with `CliError::NoDataHome`, which names those two; the library
lookup and `config` keep `NoHomeDirectory` (HOME, or CTXM_LIBRARY and XDG_CONFIG_HOME).

Tests: `../../testing/e2e/README.md` (`tests/e2e/tests/cli_library.rs`). User-facing description: `docs/cli.md`.

## Pages here
| Item | What it covers |
|---|---|
| `template-command.md` | `ctxm template new` and `template add`: the request, the refusals, the marks |
| `template-release/` | `ctxm template release`: the flow, the review and its records, what it reads; how to extend it |
| `config-library.md` | `ctxm config library`: the stored path, the replaced file, symbolic and hard links, what is refused |
| `library-status.md` | `ctxm library status` and the version list `show` prints: the flow, the records, what they leave out |
