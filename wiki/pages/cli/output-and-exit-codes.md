---
covers: [crates/cli/**, docs/**]
reviewed: 2026-10-11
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
- Escaping is `escape.rs`: control characters, tab, line breaks, quotes, backslash and invisible Unicode (Cf, line and
  paragraph separators) become escapes. The core's own escaping is private to it, so the CLI keeps this small copy for
  the porcelain fields; `Flattened::preview` is already escaped and is printed as is.
- Writing goes through `Output::line`, which returns a result: a closed pipe (`| head`) ends the command quietly with
  exit 1 (`CliError::OutputClosed`), any other write error is `error: cannot write the output` with exit 1. Never
  `println!`, which panics (exit 101) on a closed stdout. Probes: `../../testing/probes/cli-binary-probes.md`.
- Porcelain (`porcelain.rs`, described in `docs/cli.md`): tab-separated records whose first field is the kind
  (`library`, `template`, `entry`, `variable`). Later commands add kinds; existing kinds keep their fields.

## Exit codes
- **Rule (ADR-014):** 0 ok, 1 error, 2 conflicts left, 3 aborted by the user.

`exit.rs` holds one table that feeds `--help` ("Exit codes:") and `docs/cli.md` repeats the same four lines; an e2e
test (`cli_templates.rs`) compares them. A command line clap cannot parse exits 1 (clap's own 2 would clash with
conflicts); `--help` and `--version` exit 0. Codes 2 and 3 are used from the apply and resolve commands on.
