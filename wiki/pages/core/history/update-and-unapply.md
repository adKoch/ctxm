---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# Update, resolve, unapply

Approved design (ADR-004, ADR-008); planned.

## Update
Re-render from the new pin, then 3-way merge: `rendered` is base, `current` is ours, the new render is theirs. Text
uses a line-based 3-way merge (`diffy`, in the core; ADR-009); Markdown and TOML merge per section and key first. `resolve`
marks conflicts done.

- **Rule (ADR-004):** conflicts are marked and reported, never resolved silently.
- **Rule (ADR-004):** a failed apply or update leaves the project as it was (temporary files, then move into place).
- **Rule (ADR-004):** `update` and `update --all` support `--dry-run`; `update --all` stops at each conflict and
  warns about projects with uncommitted changes.
- **Rule (ADR-008):** `apply` and `update` show the diff and ask for confirmation, or run with an explicit flag
  after a `--dry-run`.

## Unapply
- **Rule (ADR-004):** unapply restores `base`, keeping local edits where they merge cleanly, and reports the rest.

See `ctxm-folder.md`, `../rendering/README.md`.
