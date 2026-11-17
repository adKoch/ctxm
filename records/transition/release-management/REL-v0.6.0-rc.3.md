---
release: v0.6.0-rc.3
plan: records/transition/release-management/v0.6-plan.md
requirement: REQ-006 (with amendments 1 and 2)
commit: tag v0.6.0-rc.3 on bf6a1a8 (final testing on 76ad434; after it only the tester's new driver and wiki upkeep)
status: superseded (owner, 2026-11-17 — add REQ-007 to 0.6 as rc.4)
approved_by:
supersedes: REL-v0.6.0-rc.2.md (changes requested by the owner, 2026-11-17)
---

# Release candidate v0.6.0-rc.3: no direct/indirect pills

Everything in rc.2 (REL-v0.6.0-rc.2.md), plus your change after reading it (REQ-006 amendment 2, TSK-136):

- **No "direct" or "indirect" pill** on entries inside "Inherits directly from" and "Inherits indirectly from"; the
  section title says the kind.
- **Forked sources keep their "forked" pill** and commit, because they share the direct section with real links.

## Scope
- **Tasks:** TSK-131 to 135 (rc.1, rc.2) and TSK-136. TSK-136 passed review in round 1.
- **Changed since rc.2:** the list component and its tests only; the sections, the API, the CLI and the version
  are as tested before.

## Results
- `scripts/check.sh`: all six steps `ok`.
- Final testing at 76ad434: every TSK-136 scenario passed, including a template that is both forked and links
  another; the rc.2 section behaviour passed again (defaults, click and keyboard, reset on reload); contrast in both
  themes, phone width, no CSP violations.
- `ctxm --version` prints `ctxm 0.6.0`; the release scenarios script has no failures.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Run this RC | `nix run "git+file:///home/adam/projects/context-manager?ref=refs/tags/v0.6.0-rc.3" -- serve --port 0`, open the printed address | the UI loads |
| 2 | No pills on links | Library, the coding card; open "Inherits indirectly from" | agents-metawork under directly, agents-base via agents-metawork under indirectly, neither with a pill |
| 3 | Forked keeps its pill | A template made by copying others (compose one if none) | its sources under "Inherits directly from", each with a "forked" pill and commit; any linked template beside them has none |
| 4 | Sections as in rc.2 | Toggle by click and Enter, reload | direct open, indirect closed after reload |
| 5 | Everything builds | `scripts/check.sh` | six steps `ok` |

## Important decisions and trade-offs
- All rc.1 and rc.2 decisions still hold (REL-v0.6.0-rc.1.md, REL-v0.6.0-rc.2.md).
- **The forked pill stays** (Leader's reading of amendment 2: you named only the direct/indirect pills). Tell me if
  you want it gone too; forked sources would then look like direct links.
- **REQ-006 §2a.1 now reads:** the kind is never told by colour alone; the section title or the forked pill says it.
