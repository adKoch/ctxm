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

Parser: `pulldown-cmark`, approved in the v0.1 plan; it gives heading offsets, and code fences are not headings.

- **Rule (ADR-006):** formatting is preserved; only what must change changes.
- **Rule (ADR-006):** golden vectors in `tests/vectors/markdown/`.
