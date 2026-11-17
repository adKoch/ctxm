---
release: v0.6.0-rc.5
plan: records/transition/release-management/v0.6-plan.md
requirement: REQ-006 (with amendments 1 and 2), REQ-007 (with amendment 1)
commit: tag v0.6.0-rc.5 on 87adf42 (final testing on a11997a; after it only the tester's new driver and wiki upkeep)
status: superseded (owner, 2026-11-17 — add REQ-008 to 0.6 as rc.6)
approved_by:
supersedes: REL-v0.6.0-rc.4.md (changes requested by the owner, 2026-11-17)
---

# Release candidate v0.6.0-rc.5: fewest inherited first, coloured forks

Everything in rc.4 (REL-v0.6.0-rc.4.md), plus your two changes after reading it (REQ-007 amendment 1):

- **Fewest inherited first is the default sort**, in the Library and in Compose. Bases come first; a reload goes back
  to it. *Name A–Z* and *Most inherited first* are still there (TSK-143).
- **Fork lines in the graph are purple**, the same colour as the "forked" pill on cards and pages: the line, its open
  arrowhead and its "forked" label. Link lines stay grey. Forks are still dashed and labelled, so colour is never the
  only sign (TSK-144).

## Scope
- **Tasks since rc.4:** TSK-143, TSK-144, both PASS in review round 1.
- **Unchanged:** the API, the CLI, the version (`ctxm 0.6.0`), and the graph's layout.

## Results
- `scripts/check.sh`: all six steps `ok`.
- Final testing at a11997a, no defects:
  - the new default in the Library and Compose, its reset on reload, and the other two choices;
  - fork colour measured in Chrome at 1280 and 2560 px: identical to the pill in both themes (light rgb(110,64,201),
    dark rgb(213,180,255)); contrast against the graph's background 6.5:1 light, 10.6:1 dark; links stay grey;
  - every earlier 0.6 browser script passed again (103 checks), including no line behind a box and the controls
    beside the filter in wide windows.
- `ctxm --version` prints `ctxm 0.6.0`; the release scenarios script: 31 ok, no failures.
- Not re-read by the tester: the two changed sentences in `docs/web-ui.md` (checked by the TSK-143 and TSK-144
  reviewers).

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Run this RC | `nix run "git+file:///home/adam/projects/context-manager?ref=refs/tags/v0.6.0-rc.5" -- serve --port 0`, open the printed address | the UI loads |
| 2 | Default sort | Open the Library, then Compose | both say *Fewest inherited first*; bases such as agents-base come first |
| 3 | Reload | Pick *Name A–Z*, reload | back to *Fewest inherited first* |
| 4 | Fork colour | Switch the Library to *Graph* (light and dark) | fork lines, arrowheads and "forked" labels in the forked pill's purple, dashed; links grey and solid |
| 5 | Everything builds | `scripts/check.sh` | six steps `ok` |

## Important decisions and trade-offs
- All rc.1–rc.4 decisions still hold (REL-v0.6.0-rc.1.md to REL-v0.6.0-rc.4.md).
- **The dropdown keeps rc.4's order** (Name A–Z, Fewest, Most), so the default is the second entry. A one-line change
  if you prefer the default listed first.
- **No new colour**: forks reuse the forked pill's colour, now also checked as a line and as label text in both
  themes. Indirect inheritance has no colour of its own; it is the chain of links.
