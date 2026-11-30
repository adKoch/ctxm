---
covers: [crates/cli/**, tests/e2e/tests/cli_*.rs]
reviewed: 2026-11-27
---
# Probing the `ctxm` binary

How to probe the built `ctxm` binary from outside: isolated runs, colours, closed pipes and exit codes.

- Isolate every run: `env -i HOME=<temp> PATH=... <vars> target/debug/ctxm ...`; never the owner's HOME or XDG dirs.
- A real terminal without a test harness: `scripts/probe-terminal-colour.sh`
  (`../../development/scripts/probe-tools.md`), or
  `script -qec "<command>" /dev/null | cat -v`, shows the ANSI codes
  (`^[[31m`); compare with `NO_COLOR=1`, `NO_COLOR=` (empty means colour stays on) and `--porcelain`.
- **Output errors:** every command must end quietly or with a plain `error:` line when stdout cannot be written. Run
  `ctxm templates | head -1` against a library with a few thousand templates (closed pipe) and `ctxm ... >/dev/full`
  (disk full). A command that prints with `println!` panics in both and exits 101, outside the fixed codes 0-3
  (ADR-014); output goes through `Output::line` (`../../../cli/output-and-exit-codes/README.md`).
- **A stdout that is not open** (`ctxm apply ... >&-`) is not a closed pipe: the runtime puts the null device
  read-write in its place, so Rust writes to it without error. Probe `apply`, `update`, `unapply` and `template
  release` three ways: `>&-` (refused before planning, exit 1, nothing written), `--dry-run >&-` (the same), `--yes <id>
  >&-` (goes on). `>/dev/null` from a shell opens it write-only and is not refused; a parent that opens it read-write
  (Python `subprocess.DEVNULL`, Node `stdio: 'ignore'`, `daemon(3)`) looks like the closed case. The gate:
  `crates/cli/src/reviewed_run.rs`, `../../../cli/output-and-exit-codes/README.md`.
- **Hostile names:** the git adapter drops template folders whose names hold control characters, and the core refuses
  such fragment, target and variable names with an escaped error, so the CLI's own escaping is reached only by
  variable values and combining marks. Test the porcelain and the preview with the same value: they can disagree
  (`'` against `\'`).
- **Escape tables in docs:** check them against real output with NBSP, U+3000, a combining mark, a private-use and an
  unassigned code point; `char::escape_debug` escapes all of these as `\u{X}`.
- **Library location edge cases**, one run each: relative `CTXM_LIBRARY` with `-C`, `library = ""` and a relative path
  hand-written in config.toml, a dangling symlink, an unreadable folder, a file instead of a folder.

More probes: `more-probes.md` (rollback of a create, escaping equivalence, a managed project by hand, commands that
ask).
