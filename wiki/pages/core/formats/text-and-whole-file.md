---
covers: [crates/core/**, tests/vectors/**]
reviewed: 2026-10-11
---
# Plain text and whole-file handlers

Approved design (ADR-006); planned.

## Plain text
Line or block append and prepend, optionally skipping duplicate lines.

## Whole file
For binary or unknown types. Only `replace` or `skip-if-exists`.
- **Rule (ADR-006):** whole-file handling offers `replace` or `skip-if-exists` only.
- **Rule (ADR-003):** with no strategy set, a target of unknown type is skipped with a warning.

Both need golden vectors under `tests/vectors/<format>/` (ADR-006).
