---
covers: [crates/cli/src/registry.rs, crates/cli/src/registry/**, crates/cli/src/replacement.rs]
reviewed: 2026-11-29
---
# The registry file (CLI side)

Built in TSK-016. The model: `../../core/history/registry.md`; its use by `update --all`: `README.md`.

## File and apply registration (`crates/cli/src/registry.rs`)
`RegistryFile::locate` uses `Environment::registry_file` (`$XDG_DATA_HOME` or `~/.local/share`, then
`ctxm/registry.toml`). `save`, through `replacement.rs` (shared with the config file), writes `registry.toml.<pid>.new`
with `create_new`, `sync_all`, then renames it over the file; on failure it removes the staged file it created (one
already there, left over or planted, is refused and kept, `ReplaceError::StagedPathTaken`: "something is already at its
staged path …, which was left as it was; the registry is unchanged") and reports the
registry unchanged. No lock between two `ctxm` processes: two applies at the same moment can lose one entry (the later
rename wins). `registry/registration.rs`: `apply` calls `Registration::prepare` after the review, before the question
(an unreadable registry refuses the apply, nothing written), and `record` after the write. A failure there is exit 1 and
says the template was applied but the project not registered, after the written summary (`../apply-command/README.md`).
No home directory: `NoDataHome` (`../library-commands/README.md`). `unapply` (TSK-036) prepares the same `Registration`
before its question, only when its plan takes the template out of the history (whole, or with its last file by any
request), and calls `remove` after the write: the project leaves the registry (`Registry::unregister`), and a template
left with no project is no longer listed. A failure there is exit 1 after the summary and says the project is still
listed (`update --all` then flags it `not-managed`); a project not listed is left alone. A project path that is not
UTF-8 is not registered (a note on stderr): the registry is TOML text.
