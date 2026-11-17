# Library graph line routing (learned reviewing TSK-141, 2026-11-17)
- rows.ts guarantees every edge joins two different rows (missing templates sit one row above their highest child;
  a loop's closing link goes to a strict descendant). drawing.ts `ends()` relies on it: a same-row edge would loop
  forever there. Watch for changes to rows.ts that break the invariant.
- With MARGIN 16 and LANE_PAD 8 the gap beside the widest row is 0 px wide: lines sharing it overlap exactly.
- Driver check for lines behind boxes: LINES_BEHIND_BOXES in agents/tester/r06rc4-ui.mjs; unit check in
  web/tests/graph-lines.test.ts (pointsAlong samples M/C/L paths).
