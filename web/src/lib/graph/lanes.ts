// Where a line that spans several rows crosses each row between its ends (DEF-007): straight down a gap between two
// boxes (or beside the row), never behind a box, so each line can be followed from its template to its source. Lines
// sharing a gap each get a lane, in the order they would cross it, so they neither overlap nor cross inside it.

import { NODE_HEIGHT, NODE_WIDTH, type Point, rowTop } from "./geometry";

/** How far a line crossing a row keeps from its boxes; two lines in one gap run at least this far apart too. */
const LANE_PAD = 8;

export interface Route {
  start: Point;
  end: Point;
  /** The rows strictly between the two ends, in the order the line crosses them. */
  between: number[];
}

/** A line's straight run through a row it crosses, from the side it comes in to the side it leaves. */
export interface Pass {
  entry: Point;
  exit: Point;
}

/** A route with its pass through each row between its ends, in order. */
export type Passing<R extends Route> = R & { passes: Pass[] };

/** How far lanes beside the rows reach out of the drawing, each side, keeping `LANE_PAD` to its edge. */
export interface Overhang {
  left: number;
  right: number;
}

/**
 * A free span of a row, as the x range a line may take in it. Beside the row its outer end yields when the lines
 * there need more room: beside the widest row the margin alone leaves none.
 */
interface Gap {
  left: number;
  right: number;
  side: "left" | "between" | "right";
}

interface Crossing {
  row: number;
  /** Where the straight way from start to end crosses the row's middle. */
  wanted: number;
  x: number;
}

/** Each route with its passes; `boxLefts` holds each row's box x, any order. */
export function passesThroughRows<R extends Route>(
  routes: readonly R[],
  boxLefts: readonly number[][],
  width: number,
): Passing<R>[] {
  const gaps = boxLefts.map((lefts) => gapsOf(lefts, width));
  const lines = routes.map((route) => ({ route, crossings: route.between.map((row) => crossingOf(route, row)) }));
  for (const [gap, inGap] of sharedGaps(
    lines.flatMap((line) => line.crossings),
    gaps,
  )) {
    putInLanes(inGap, roomFor(inGap.length, gap));
  }
  return lines.map(({ route, crossings }) => ({
    ...route,
    passes: crossings.map((crossing) => passOf(route, crossing)),
  }));
}

/** How far the passes reach past `LANE_PAD` from either side of a drawing `width` wide. */
export function overhangOf(lines: readonly Passing<Route>[], width: number): Overhang {
  const xs = lines.flatMap((line) => line.passes.map((pass) => pass.entry.x));
  return {
    left: LANE_PAD - Math.min(LANE_PAD, ...xs),
    right: Math.max(width - LANE_PAD, ...xs) - (width - LANE_PAD),
  };
}

/** Between each two boxes, and beside the row. */
function gapsOf(lefts: readonly number[], width: number): Gap[] {
  const sorted = [...lefts].sort((one, other) => one - other);
  const rightSides = [0, ...sorted.map((left) => left + NODE_WIDTH)];
  return rightSides.map((after, index) => ({
    left: after + LANE_PAD,
    right: (sorted[index] ?? width) - LANE_PAD,
    side: sideOf(index, sorted.length),
  }));
}

function sideOf(index: number, boxes: number): Gap["side"] {
  if (index === 0) {
    return "left";
  }
  return index === boxes ? "right" : "between";
}

function crossingOf(route: Route, row: number): Crossing {
  const middle = rowTop(row) + NODE_HEIGHT / 2;
  const share = (middle - route.start.y) / (route.end.y - route.start.y);
  const wanted = route.start.x + share * (route.end.x - route.start.x);
  return { row, wanted, x: wanted };
}

/** The crossings by the gap each takes: the one of its row nearest its wanted x. */
function sharedGaps(crossings: readonly Crossing[], gaps: readonly Gap[][]): Map<Gap, Crossing[]> {
  const sharing = new Map<Gap, Crossing[]>();
  for (const crossing of crossings) {
    const gap = nearestGap(gaps[crossing.row] ?? [], crossing.wanted);
    sharing.set(gap, [...(sharing.get(gap) ?? []), crossing]);
  }
  return sharing;
}

function nearestGap(gaps: readonly Gap[], wanted: number): Gap {
  const distance = (gap: Gap): number => Math.abs(clamped(wanted, gap) - wanted);
  const nearest = gaps.reduce<Gap | undefined>(
    (best, gap) => (best === undefined || distance(gap) < distance(best) ? gap : best),
    undefined,
  );
  return nearest ?? { left: wanted, right: wanted, side: "between" };
}

function clamped(x: number, gap: Gap): number {
  return Math.min(Math.max(x, gap.left), gap.right);
}

/** A gap beside the row widened outwards until `count` lanes fit; a gap between two boxes stays as it is. */
function roomFor(count: number, gap: Gap): Gap {
  const short = (count - 1) * LANE_PAD - (gap.right - gap.left);
  if (short <= 0 || gap.side === "between") {
    return gap;
  }
  return gap.side === "left" ? { ...gap, left: gap.left - short } : { ...gap, right: gap.right + short };
}

/** Each as near its wanted x as the gap and its neighbours allow; spread evenly when the gap is too narrow. */
function putInLanes(inGap: Crossing[], gap: Gap): void {
  inGap.sort((one, other) => one.wanted - other.wanted);
  const room = gap.right - gap.left;
  if (inGap.length > 1 && room < (inGap.length - 1) * LANE_PAD) {
    spreadEvenly(inGap, gap);
    return;
  }
  for (const [index, crossing] of inGap.entries()) {
    const before = inGap[index - 1];
    crossing.x = Math.max(clamped(crossing.wanted, gap), before === undefined ? gap.left : before.x + LANE_PAD);
  }
  for (let index = inGap.length - 1; index >= 0; index--) {
    const crossing = inGap[index] as Crossing;
    const after = inGap[index + 1];
    crossing.x = Math.min(crossing.x, after === undefined ? gap.right : after.x - LANE_PAD);
  }
}

function spreadEvenly(inGap: Crossing[], gap: Gap): void {
  for (const [index, crossing] of inGap.entries()) {
    crossing.x = gap.left + ((gap.right - gap.left) * index) / (inGap.length - 1);
  }
}

function passOf(route: Route, crossing: Crossing): Pass {
  const top = { x: crossing.x, y: rowTop(crossing.row) };
  const bottom = { x: crossing.x, y: rowTop(crossing.row) + NODE_HEIGHT };
  return route.end.y < route.start.y ? { entry: bottom, exit: top } : { entry: top, exit: bottom };
}
