---
covers: [crates/cli/**, docs/**]
reviewed: 2026-11-29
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
- Escaping (one function per grammar, escape once, error messages): `escaping.md`.
- Writing goes through `Output::line`, which returns a result: a closed pipe (`| head`) ends the command quietly with
  exit 1 (`CliError::OutputClosed`), any other write error is `error: cannot write the output` with exit 1. Never
  `println!`, which panics (exit 101) on a closed stdout. Probes: `../../testing/probes/cli-binary-probes/README.md`.
- Porcelain records, their modules and fixed words: `porcelain.md`.
- A stdout that is not open when ctxm starts (descriptor 1 missing, as after `>&-`) is not a closed pipe: the runtime
  puts the null device, read-write, in its place, so output would vanish. `apply`, `update`, `unapply` and
  `template release` (`reviewed_run.rs`) refuse such a run before they plan when it would ask the question or is a
  `--dry-run`: one `error: stdout is not open, ...` line, exit 1, nothing written. A `--yes <id>` run goes on: it asks
  nothing, and its dry run showed the review. A shell's `>/dev/null` (write-only) is the user's choice; a parent that
  discards stdout read-write (Python's `DEVNULL`, Node's `stdio: 'ignore'`, `daemon(3)`) looks like a stdout that is
  not open and is refused unless it passes `--yes`. The text: `docs/cli.md` (Output).

## Exit codes
- **Rule (ADR-014):** 0 ok, 1 error, 2 conflicts left, 3 aborted by the user.

`exit.rs` holds one table that feeds `--help` ("Exit codes:") and `docs/cli.md` repeats the same four lines; an e2e test
(`cli_templates.rs`) compares them. A command line clap cannot parse exits 1 (clap's own 2 would clash with conflicts)
with one escaped and cut `error:` line (`usage.rs`, `usage-line.md`); `--help` and `--version` exit 0. `apply`,
`update`, `unapply` and `template release` exit 3 unless the answer is yes. 2: `status` while the lock records a
conflicted file, `resolve` while others are left (TSK-039, `commands/status.rs::conflicts_status`), and `update` when
files are left conflicted (`../update-command/README.md`). `status` exits 1 when a version's release moved or is gone,
as `docs/cli.md` says. `update --all` ends with the worst of its projects: 1 after a failure, 2 when stopped at
conflicts, 3 when one was declined (`../update-all/README.md`).

## Pages here
| Item | What it covers |
|---|---|
| `escaping.md` | Escaping and its grammars: one function per grammar, escape once, error messages |
| `porcelain.md` | The porcelain records: the code's layout and modules |
| `porcelain-kinds.md` | The record kinds each command prints and the rules for their fields |
| `clash-warning.md` | The clash warning in every review and `ctxm status` |
| `usage-line.md` | The one line a command line ctxm cannot understand gets, and the help it points to |
