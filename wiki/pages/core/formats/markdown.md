---
covers: [crates/core/**, tests/vectors/markdown/**]
reviewed: 2026-10-11
---
# Markdown handler

Approved design (ADR-006, ADR-003, ADR-004); planned. Unit of merge: the heading section.

- A smart append adds into a matching heading instead of duplicating it.
- `section-merge` appends or replaces per section; it is the default strategy for existing Markdown targets
  (ADR-003).
- On update, merges go per section first, then line-based 3-way (ADR-004).

Parser candidates: `pulldown-cmark` or `comrak`, confirmed by the task (ADR-002).

- **Rule (ADR-006):** formatting is preserved; only what must change changes.
- **Rule (ADR-006):** golden vectors in `tests/vectors/markdown/`.
