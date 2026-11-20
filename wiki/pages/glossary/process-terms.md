---
covers: []
reviewed: 2026-11-20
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
- **main** — the session that talks to the owner, writes request sets and dispatches the agents; it never writes
  code (`ctxm/README.md`). Before 2026-11-20 it was the **Leader** (ADR-001).
- **planner, foundation-worker, standard-worker, inspector, problem-solver, reviewer, release-tester, librarian** —
  the agents of the ctxm templates (`.claude/agents/`). Retired names: **worker** (now foundation-worker and
  standard-worker), **tester** (now release-tester).
- **record** — a REQ, ADR, TSK, DEF or release file under `records/`, the archive up to release 0.7; new work is
  recorded in `ctxm/` (request sets, plans, releases).
- **MVP / release 0.1** — the scope in REQ-001 section 4.
- **MiniJinja** — the templating engine (ADR-007).
