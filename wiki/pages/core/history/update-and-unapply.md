---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# Update, resolve, unapply

Approved design (ADR-004, ADR-008, ADR-014); the update plan is built (TSK-015, `update-plan.md`), the unapply
plan too (TSK-034, `unapply-plan.md`); the commands follow.

## Update
Re-render from the new pin, then 3-way merge: `rendered` is base, `current` is ours, the new render is theirs. Text
uses a line-based 3-way merge (`diffy`, in the core; ADR-009); Markdown and TOML merge per section and key first.
`resolve` marks conflicts done.

- **Rule (ADR-004):** conflicts are marked and reported, never resolved silently.
- **Rule (ADR-004):** a failed apply or update leaves the project as it was (temporary files, then move into place).
- **Rule (ADR-004):** `update` and `update --all` support `--dry-run`; `update --all` stops at each conflict and
  warns about projects with uncommitted changes.
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation, or run with an explicit flag
  after a `--dry-run`.

## Review step (ADR-014)
- **Rule (ADR-014):** every command that changes files first prints a per-file summary (path, merge type, what
  changes, `EXECUTABLE` and code-running marks), says how many changes can run code, and asks
  `Apply? [y/N/d=show diff]`: always, default No.
- **Rule (ADR-014):** `--dry-run` never writes; `--yes` skips the question only for the same plan a `--dry-run`
  showed (the dry run prints an identifier of the plan, for example a hash).
- **Rule (ADR-014):** the exit code is 2 when conflicts are left (`../../cli/output-and-exit-codes.md`).

For an apply, the core gives the summary's content (per file: path, merge type, change, executable flag, code-running
marks, warnings), the count of changes that can run code, and the plan identifier, a SHA-256 hash:
`apply-plan.md` (TSK-014); an update plan gives the same and its conflict count (`update-plan.md`).

## Unapply
- **Rule (ADR-004):** unapply restores `base`, keeping local edits where they merge cleanly, and reports the rest.

The plan is built (TSK-034, `unapply-plan.md`): the same review content, code-running count and identifier rules
as an apply; the command is TSK-036.

See `ctxm-folder.md`, `project-files.md`, `../rendering/README.md`.
