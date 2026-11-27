# audit-scan-names-and-tool-list
Proposed by: inspector, task `REQ-012-2G-audit-followups` (inspection r2, 2026-11-27; placed by main as a proposal,
2G merged).

- `write_control_findings` (`scripts/lib/advisories-scan.sh:58-64`) names none of its parameters, unlike its twin
  `write_lock_findings` (`scripts/audit.sh:143-150`) and every other function there; naming them makes the pairing
  plain (nit 1).
- `scripts/audit/tests/refresh-tools.mjs:12-32`, `REFRESH_TOOLS`: the header should say that a tool the refresh or its
  stand-ins start by name is added here, and how to find one that is missing; today a missing one fails with a bash
  `command not found` buried in stderr (nit 2).
Neither changes behaviour.
