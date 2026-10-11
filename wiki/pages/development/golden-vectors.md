---
covers: [tests/vectors/**]
reviewed: 2026-10-11
---
# Golden vector layout

A golden vector is a recorded input with its expected output, kept as files. Why they exist and when they are
required: `../testing/golden-vectors.md`.

## Layout
- One folder per format: `tests/vectors/<format>/` (ADR-001, ADR-006), for example `markdown`, `toml`, `text`.
- A vector is a case inside that folder holding its inputs and expected output.

The exact case file naming and the runner are decided by the first task that adds vectors; it records them here.

- **Rule (ADR-006):** every handler change comes with golden vectors in `tests/vectors/<format>/`.
- **Rule (ADR-001):** every merge change comes with golden vectors.

`scripts/test.sh` runs them with the unit tests.
