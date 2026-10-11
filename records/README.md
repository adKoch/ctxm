# Records

Organised by ITIL 5 lifecycle activity and practice: `records/<activity>/<practice>/<ID>-<slug>.md`.
References between records always use IDs, so moving a file never breaks a reference.

| Record | Template | Path |
|---|---|---|
| Requirements (REQ) | owner-approved text, owner quoted with dates | `discover/business-analysis/` |
| Decisions (ADR) | ADR: context, decision, consequences, owner's words | `design/architecture-management/` |
| Tasks (TSK) | task item (CLAUDE.md) | `build/software-development-and-management/` |
| Proposed corrections | task item, `status: proposed` | `build/software-development-and-management/proposed/` |
| Defects (DEF) | ISO/IEC/IEEE 29119-3 incident report | `build/service-validation-and-testing/` |
| Changes (CHG) | ITIL RFC fields | `transition/change-enablement/` |
| Release plans and candidates (REL) | `v<x.y>-plan.md`, `REL-v<x.y.z>-rc.<n>.md` | `transition/release-management/` |
