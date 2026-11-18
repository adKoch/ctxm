---
covers: []
reviewed: 2026-11-18
---
# Process and architecture terms

The process and architecture terms the project uses, with where each is defined.

- **format handler** — defines a file type's unit of merge and smart operations (ADR-006).
- **golden vector** — recorded input with expected output in `tests/vectors/<format>/` (ADR-001, ADR-006).
- **port** — a core-owned interface to the outside: `LibraryStore`, `ProjectFiles` (ADR-002).
- **adapter** — an implementation of a port, such as the local git library (ADR-002).
- **hexagonal** — core with ports, no adapter knowledge (ADR-002).
- **local mode / hosted mode** — local server with local storage, or a separate hosted server; hosted is later
  (ADR-002, ADR-005).
- **minimal tier / full tier** — verification levels in `.claude/rules/verification.md` (ADR-001).
- **Leader** — the main session that plans and dispatches, never writes code (ADR-001).
- **worker, reviewer, tester, librarian** — the subagent roles (ADR-001).
- **record** — REQ or ADR file under `records/` (ADR-001).
- **MVP / release 0.1** — the scope in REQ-001 section 4.
- **MiniJinja** — the templating engine (ADR-007).
