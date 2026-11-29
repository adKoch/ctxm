---
covers: [crates/core/**]
reviewed: 2026-11-29
---
# Update, resolve, unapply

Approved design (ADR-004, ADR-008, ADR-014); the update plan is built (TSK-015, `plans/update/README.md`), the unapply
plan too (TSK-034, `plans/unapply-plan/README.md`); so are `ctxm update` (TSK-035, `../../cli/update-command/README.md`)
and
`ctxm resolve` (TSK-039, `resolve.md`) and `ctxm unapply` (TSK-036, `../../cli/unapply-command/README.md`).

## Update
Re-render from the new pin, then 3-way merge: `rendered` is base, `current` is ours, the new render is theirs. A
project's templates are rendered as one whole, each at its own pin: an update moves each
template to its latest version, or the one named (ADR-022 §1–2, TSK-153; REQ-010; `plans/update/pins.md`). Text
uses a line-based 3-way merge (`diffy`, in the core; ADR-009); Markdown, TOML and JSON merge per section and key first.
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
- **Rule (ADR-014):** the exit code is 2 when conflicts are left (`../../cli/output-and-exit-codes/README.md`).

For an apply, the core gives the summary's content (per file: path, merge type, change, executable flag, code-running
marks, warnings), the count of changes that can run code, and the plan identifier, a SHA-256 hash:
`plans/apply/README.md` (TSK-014); an update plan gives the same and its conflict count (`plans/update/README.md`).

## Unapply
- **Rule (ADR-004):** unapply restores `base`, keeping local edits where they merge cleanly, and reports the rest.

The plan is built (TSK-034, `plans/unapply-plan/README.md`): the same review content, code-running count and identifier
rules
as an apply; the command: `../../cli/unapply-command/README.md`. Taking one template out of several re-plans the others
as
an update at their pin and reads the library; only the last template is unapplied without it (ADR-022 §2, TSK-155,
`plans/unapply-plan/README.md`).

See `ctxm-folder/README.md`, `project-files/README.md`, `../rendering/README.md`.

Unapply restore, to probe when the Markdown handler or unapply changes (TSK-042, ADR-016): its theirs is the stored
base, which lacks the template's headings, so a Markdown file the template added a section to falls back to the
line merge (an edit on the line before the template's part conflicts; nothing is lost, the original is held). A held
file keeps its template listed in the lock; once the last file of a template is released, by any request, the
template leaves the lock too (TSK-036), so no template is left with no files.
