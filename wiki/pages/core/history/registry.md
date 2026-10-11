---
covers: [crates/core/**]
reviewed: 2026-10-11
---
# Registry

Approved design (ADR-004); planned. The library keeps a registry: project paths per template.

- It exists only so `update --all <template>` can reach projects; it holds no history.
- **Rule (ADR-004):** a missing project is flagged, not an error.

History stays in each project's `.ctxm/` (`ctxm-folder.md`).
