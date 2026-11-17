// The library graph's fixed sizes, shared by the drawing and the lanes its lines take through rows.

export const NODE_WIDTH = 176;
export const NODE_HEIGHT = 68;
export const GAP_X = 32;
/** Room between rows for the curves and a fork's label. */
export const GAP_Y = 64;
/** Room around the graph; beside the widest row it is where a line crossing that row can run. */
export const MARGIN = 16;

export interface Point {
  x: number;
  y: number;
}

/** The y of the top edge of each box in `row`. */
export function rowTop(row: number): number {
  return MARGIN + row * (NODE_HEIGHT + GAP_Y);
}
