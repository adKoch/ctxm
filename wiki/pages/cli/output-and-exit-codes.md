---
covers: [crates/cli/**, docs/**]
reviewed: 2026-10-11
---
# Output and exit codes

Approved design (ADR-014); planned (TSK-027). Every command follows these conventions.

## Output
- **Rule (ADR-014):** colours only on a terminal; `NO_COLOR` is respected.
- **Rule (ADR-014):** `--porcelain` gives stable, plain, line-based output for scripts and the web UI; the CLI and the
  web UI share one plan and porcelain format.
- **Rule (ADR-014):** template-supplied text (names, paths, descriptions) is always printed escaped, so a template
  cannot put control sequences on the user's terminal.

Output through a pipe has no colour either. The porcelain format is documented in `docs/`.

## Exit codes
- **Rule (ADR-014):** 0 ok, 1 error, 2 conflicts left, 3 aborted by the user.

They are listed in `--help` and in `docs/`; the two must agree.
