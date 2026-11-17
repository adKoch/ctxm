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

/** A free span of a row, as the x range a line may take in it. */
interface Gap {
  left: number;
  right: number;
}

interface Crossing {
  row: number;
  /** Where the straight way from start to end crosses the row's middle. */
  wanted: number;
  x: number;
}

/** For each route, its pass through each row between its ends; `boxLefts` holds each row's box x, any order. */
export function passesThroughRows(routes: readonly Route[], boxLefts: readonly number[][], width: number): Pass[][] {
  const gaps = boxLefts.map((lefts) => gapsOf(lefts, width));
  const crossings = routes.map((route) => route.between.map((row) => crossingOf(route, row)));
  const sharing = new Map<string, Crossing[]>();
  for (const crossing of crossings.flat()) {
    const rowGaps = gaps[crossing.row] ?? [];
    const gap = nearestGap(rowGaps, crossing.wanted);
    const key = `${crossing.row}\n${gap}`;
    sharing.set(key, [...(sharing.get(key) ?? []), crossing]);
    crossing.x = rowGaps[gap]?.left ?? 0;
  }
  for (const [key, inGap] of sharing) {
    const [row, gap] = key.split("\n").map(Number);
    putInLanes(inGap, gaps[row ?? 0]?.[gap ?? 0] ?? { left: 0, right: 0 });
  }
  return routes.map((route, index) => (crossings[index] ?? []).map((crossing) => passOf(route, crossing)));
}

/** Between each two boxes, and beside the row: the margin leaves room there even beside the widest row. */
function gapsOf(lefts: readonly number[], width: number): Gap[] {
  const sorted = [...lefts].sort((one, other) => one - other);
  const rightSides = [0, ...sorted.map((left) => left + NODE_WIDTH)];
  return rightSides.map((after, index) => ({ left: after + LANE_PAD, right: (sorted[index] ?? width) - LANE_PAD }));
}

function crossingOf(route: Route, row: number): Crossing {
  const middle = rowTop(row) + NODE_HEIGHT / 2;
  const share = (middle - route.start.y) / (route.end.y - route.start.y);
  const wanted = route.start.x + share * (route.end.x - route.start.x);
  return { row, wanted, x: wanted };
}

function nearestGap(gaps: readonly Gap[], wanted: number): number {
  const distances = gaps.map((gap) => Math.abs(clamped(wanted, gap) - wanted));
  return distances.indexOf(Math.min(...distances));
}

function clamped(x: number, gap: Gap): number {
  return Math.min(Math.max(x, gap.left), gap.right);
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
