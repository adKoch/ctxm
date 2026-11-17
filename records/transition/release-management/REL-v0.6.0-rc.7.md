---
release: v0.6.0-rc.7
plan: records/transition/release-management/v0.6-plan.md
requirement: REQ-006 (with amendments 1 and 2), REQ-007 (with amendment 1), REQ-008 (with amendment 1)
commit: tag v0.6.0-rc.7 on d0f2e27 (final testing on ac4a3b5; after it only the tester's driver, wiki upkeep and records)
status: accepted
approved_by: adam koc (chat, 2026-11-17 — "Approve"); tagged v0.6.0 on d0f2e27
supersedes: REL-v0.6.0-rc.6.md (changes requested by the owner, 2026-11-17)
---

# Release candidate v0.6.0-rc.7: outline without "also under", quieter names

Everything in rc.6 (REL-v0.6.0-rc.6.md), plus your two changes after trying it (REQ-008 amendment 1):

- **No "also under"** (TSK-149): a template with two parents appears under each parent as a normal entry, with its
  whole branch both times, so every place reads the same. Each place folds on its own; the filter shows a match at
  every place with its path.
- **Names without underline** (TSK-149): outline names are underlined only while the pointer is over them or they have
  keyboard focus. Names elsewhere (list, cards, pages) are unchanged.
- **User guide** (TSK-150): says a link loop is shown once at each place it is reached from.

## Scope
- **Tasks since rc.6:** TSK-149, TSK-150 (a correction), both PASS in review round 1. No defects.
- **Unchanged:** the API, the CLI, the version (`ctxm 0.6.0`), the list, cards, graph and network.

## Results
- `scripts/check.sh`: all six steps `ok` (on d0f2e27 too).
- Final testing at ac4a3b5, no defects: a new browser driver checked the two-parent case, folding each place, the
  filter at both places, and the underline at rest, on hover and on focus, in light and dark; all earlier 0.6 drivers
  re-run (two outline checks updated from "also under" to the new behaviour).
- The release package builds (static musl binary); `ctxm --version` prints `ctxm 0.6.0`.
- Known test note, not a defect: one earlier check comparing the graph and network legend widths fails at 1280 px by
  15 px in the test browser. It fails the same way on rc.6, which passed it before; rc.7 did not touch the legends.
  Cause not found (likely the headless window's scrollbar).

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Run this RC | `nix run "git+file:///home/adam/projects/context-manager?ref=refs/tags/v0.6.0-rc.7" -- serve --port 0`, open the printed address | the UI loads on List |
| 2 | Two parents | Pick *Outline*; find game-code | it appears under godot and under release-planning the same way, no "also under" |
| 3 | Folding | Fold a template that appears twice | only that place closes |
| 4 | Underline | Look at names; point at one; Tab to one | no underline at rest; underlined on hover and on focus; Enter opens it |
| 5 | Everything builds | `scripts/check.sh` | six steps `ok` |

## Important decisions and trade-offs
- All rc.1–rc.6 decisions still hold, except the outline's "also under" line (rc.6), replaced by your choice.
- **Your two choices (amendment 1):** the whole branch repeated at each place; underline on hover and focus, in the
  outline only.
- **A deep or wide diamond makes the outline longer**, since branches repeat; a link loop reached from two places shows
  at both, still never without end. Limiting this was left out.
- **The shared button** gained an "underline on hover" option used only by the outline; other buttons look as before.
