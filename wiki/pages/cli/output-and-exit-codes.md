---
covers: [crates/cli/**, crates/library-git/src/error.rs, docs/**]
reviewed: 2026-10-12
---
# Output and exit codes

Approved design (ADR-014); built in TSK-027. Every command follows these conventions.

## Output
- **Rule (ADR-014):** colours only on a terminal; `NO_COLOR` is respected.
- **Rule (ADR-014):** `--porcelain` gives stable, plain, line-based output for scripts and the web UI; the CLI and the
  web UI share one plan and porcelain format.
- **Rule (ADR-014):** template-supplied text (names, paths, descriptions) is always printed escaped, so a template
  cannot put control sequences on the user's terminal.

Output through a pipe has no colour either. Results go to stdout, notes (which library was used) and `error: ...`
lines to stderr.

- Colour is decided per stream in `style.rs` (terminal, not `NO_COLOR`, not `--porcelain`); only the `error:` prefix
  and `show`'s heading are painted. No colour crate: two ANSI codes.
- Escaping is the core's `ctxm_core::library::escaped` (`library/paths.rs`), the only escaping function in the
  workspace: control characters, tab, line breaks, double quote, backslash, invisible Unicode (Cf, line and paragraph
  separators) and non-printing characters become escapes; the apostrophe stays. The CLI calls it for porcelain fields,
  template names and error paths; `Flattened::preview` (names and variable values) and `RenderError`'s message
  call it too and are printed as is, so `show` and `--porcelain show` never disagree. To change the grammar, change it
  there and in `docs/cli.md`.
- File content has its own grammar beside it, `ctxm_core::library::escaped_keeping_lines` (public since TSK-172;
  quotes and backslashes stay, control and invisible characters become `\u{X}`): `diff` (in the core) and
  `draft show <file>`'s line text use it, never a copy.
- Error messages use it too, never Rust's `{:?}` (TSK-032; for `&str` the output is the same today, but a grammar
  change would not reach `{:?}`). The git library's errors call `quoted`/`quoted_path` (`library-git/src/error.rs`:
  double quotes around `escaped`); the CLI's `shown` (`cli/src/error.rs`) does the same. A **path that is not UTF-8**
  is shown lossily: each invalid byte sequence becomes U+FFFD, then the text is escaped (`lib\xff` prints as
  `"lib�"`), never as Debug's `\xFF`. `docs/cli.md` (Output) says the same in the same words.
- Escape once. `StoreError`, `OpenError` and `CreateError` are printed as they are, so the name is escaped where the
  message is made; so is a git or io reason, which can quote a library path (`tree::failure`, `create::failed`;
  TSK-033). An `OpenError` that becomes a `CreateError` reason is already escaped and goes in as it is.
  `WriteError::Failed` and the `ProjectError` variants escape what they hold when printed, so an
  adapter puts names into them raw, in backticks; a name escaped first comes out escaped twice (`\\\"`).
- Writing goes through `Output::line`, which returns a result: a closed pipe (`| head`) ends the command quietly with
  exit 1 (`CliError::OutputClosed`), any other write error is `error: cannot write the output` with exit 1. Never
  `println!`, which panics (exit 101) on a closed stdout. Probes: `../testing/probes/cli-binary-probes/README.md`.
- Porcelain records, their modules and fixed words: `porcelain.md`.

## Exit codes
- **Rule (ADR-014):** 0 ok, 1 error, 2 conflicts left, 3 aborted by the user.

`exit.rs` holds one table that feeds `--help` ("Exit codes:") and `docs/cli.md` repeats the same four lines; an e2e
test (`cli_templates.rs`) compares them. A command line clap cannot parse exits 1 (clap's own 2 would clash with
conflicts); `--help` and `--version` exit 0. `apply`, `update` and `unapply` exit 3 unless the answer is yes. 2:
`status`
while the lock records a conflicted file, `resolve` while others are left (TSK-039,
`commands/status.rs::conflicts_status`), and `update` when files are left conflicted (`update-command/README.md`).
`update --all` ends with the worst of its projects: 1 after a failure, 2 when stopped at conflicts, 3 when one was
declined (`update-all/README.md`).
