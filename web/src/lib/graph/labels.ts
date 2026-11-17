// Where each fork's "forked" label sits: on one of its line's curves, never over another label or a box. Lines that
// leave one template together (two forks of `forklink`) would otherwise put their labels on the same spot (DEF-007).
// Each label takes the first free place: the middle of each of its curves, from its template on, then points nearer
// their ends; with none free it takes the middle of the first curve.

import { NODE_HEIGHT, NODE_WIDTH, type Point } from "./geometry";

/** About the size of the word "forked" in the graph's small text, with a little room around it. */
const LABEL_WIDTH = 52;
const LABEL_HEIGHT = 18;
/** Where on a curve a label may sit, the middle first. */
const PLACES_ON_CURVE = [0.5, 0.3, 0.7, 0.15, 0.85];

/** A curve of a line, leaving and arriving upright (`drawing.ts`). */
export interface Curve {
  from: Point;
  to: Point;
}

/** A label's place for each fork, given each fork's curves in order from its template; `boxes` are the boxes' corners. */
export function labelPlaces(forks: readonly Curve[][], boxes: readonly Point[]): Point[] {
  const taken: Point[] = [];
  const places = new Map<number, Point>();
  for (const index of fewestCurvesFirst(forks)) {
    const curves = forks[index] ?? [];
    const candidates = PLACES_ON_CURVE.flatMap((share) => curves.map((curve) => pointOn(curve, share)));
    const place = candidates.find((candidate) => isFree(candidate, taken, boxes)) ?? candidates[0] ?? { x: 0, y: 0 };
    taken.push(place);
    places.set(index, place);
  }
  return forks.map((_, index) => places.get(index) ?? { x: 0, y: 0 });
}

/** A line with one curve has the fewest places to choose from, so it chooses first. */
function fewestCurvesFirst(forks: readonly Curve[][]): number[] {
  return forks.map((_, index) => index).sort((one, other) => (forks[one]?.length ?? 0) - (forks[other]?.length ?? 0));
}

/** The cubic `M from C from.x mid, to.x mid, to` at `share` of the way. */
function pointOn(curve: Curve, share: number): Point {
  const across = share * share * (3 - 2 * share);
  const down = 1.5 * share * (1 - share) + share * share * share;
  return {
    x: curve.from.x + (curve.to.x - curve.from.x) * across,
    y: curve.from.y + (curve.to.y - curve.from.y) * down,
  };
}

function isFree(place: Point, taken: readonly Point[], boxes: readonly Point[]): boolean {
  const clearOfLabels = taken.every(
    (other) => Math.abs(other.x - place.x) >= LABEL_WIDTH || Math.abs(other.y - place.y) >= LABEL_HEIGHT,
  );
  return clearOfLabels && boxes.every((box) => !overlapsBox(place, box));
}

function overlapsBox(place: Point, box: Point): boolean {
  const left = place.x - LABEL_WIDTH / 2;
  const top = place.y - LABEL_HEIGHT / 2;
  return (
    left < box.x + NODE_WIDTH && left + LABEL_WIDTH > box.x && top < box.y + NODE_HEIGHT && top + LABEL_HEIGHT > box.y
  );
}
