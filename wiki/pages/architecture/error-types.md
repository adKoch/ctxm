---
covers: [crates/*/src/**/error.rs, crates/cli/src/error.rs, crates/server/src/api/error.rs, crates/server/src/api/refusal.rs]
reviewed: 2026-11-29
---
# Error types

The error enums of each crate, how an error reaches the user and where untrusted text is escaped; the rules are
`.claude/rules/rust.md` (rules 6 to 8).

## Per crate
| Crate | Error types |
|---|---|
| `core` | one per concern, each in its module's `error.rs` unless noted: `ApplyError`, `UpdateError`, `UnapplyError`, `ResolveError`, `DraftError` (and `PreviewError` in `draft/preview.rs`), `HistoryError` (`ProjectError`, the port's, in `history/port.rs`), `RegistryError`, `LibraryError`; in `library/`: `WriteError` (`writer.rs`), `CopyError` and `ComposeError` (`copy/error.rs`), `AuthorError` (`author/error.rs`), `ReleaseError` and `OpenCommitError` (`releases/`), `VersionError` (`version/`); `HandlerError` (`handler.rs`) |
| `core`, structs | `StoreError(String)` (the `LibraryStore` port's failure, `library/store.rs`), `RenderError { fragment, problem }` with `RenderProblem` (`rendering/error.rs`) |
| `library-git` | `OpenError` (`error.rs`), `CreateError` (`create.rs`) |
| `project-fs` | none of its own: it returns the core's `ProjectError` |
| `cli` | `CliError` (`error.rs`): `NoHomeDirectory`, `NoDataHome`, `NoLibrary`, `LibraryExists`, `OutputClosed`, `OutputNotOpen`, `Failed(String)`, `NotUnderstood` (a command line clap refused: its statement and the help to read); a core error is turned into `Failed` with its message |
| `server` | `ApiError` (`api/error.rs`) with the constructors in `api/refusal.rs`: a status and a word per core refusal (`../security/trust-boundaries.md`) |

## How an error is printed
- The CLI prints once, in `main.rs`: `Output::report_error` writes `error: <message>` to stderr and the exit status
  is 1 (`../cli/output-and-exit-codes/README.md`). `OutputClosed` prints nothing.
- The server sends `{ error, message, cli }` with the word's status (`../server/api-contract.md`).
- A core error's `Display` says what the user can do; a variant carries the facts (names, paths), not a ready
  sentence.

## Escaping
Text from a template, the library or a path is escaped where the message is made, with `ctxm_core::library::escaped`
(`quoted` and `quoted_path` in `library-git/src/error.rs`, `shown` in `cli/src/error.rs`), and never with `{:?}`.
Escape once: which enums hold text already escaped and which escape when printed is in
`../cli/output-and-exit-codes/escaping.md`.

`LibraryError` shows its names three ways (`Display` escaped, `raw_message()` as they are, for a porcelain field the CLI
escapes once, and `Names::OneLine` for the library status's `unreadable` line); an error that holds a template's name as
text (`ReleaseError`) escapes it in its own `Display`.
