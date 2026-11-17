# Library graph line routing (learned reviewing TSK-141 and TSK-142, 2026-11-17)
- rows.ts guarantees every edge joins two different rows (missing templates sit one row above their highest child;
  a loop's closing link goes to a strict descendant). Since TSK-142 drawing.ts `ends()` no longer loops on a
  same-row edge (`rowsBetween` is bounded; the two boxes are joined top to top).
- Since TSK-142 a gap beside a row widens outwards when its lines need lanes; `overhangOf` shifts the whole drawing
  right and grows its width. A gap between two boxes still spreads lines evenly, closer than 8 px when crowded.
- "Output unchanged" for a refactor of lanes/labels can be checked by reasoning: nearestGap tie-break (first minimum),
  label order (stable sort, fewest curves first) and `taken` insertion order must all stay the same.
- Driver check for lines behind boxes: LINES_BEHIND_BOXES in agents/tester/r06rc4-ui.mjs; unit check in
  web/tests/graph-lines.test.ts (pointsAlong samples M/C/L paths).
