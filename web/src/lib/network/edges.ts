// The network's lines (REQ-008 §2a.4): from the edge of one box to the edge of the other, the arrowhead's tip just
// outside the box it points at. Two templates joined by several lines (a link and a fork, a loop's two links) get
// lines bowed apart, so each stays visible with its own arrowhead and "forked" label.

import { NODE_HEIGHT, NODE_WIDTH, type Point } from "../graph/geometry";
import type { GraphEdge } from "../graph/model";
import type { Positions } from "./layout";

export interface NetworkLine {
  edge: GraphEdge;
  /** The SVG path: straight, or a quadratic curve when bowed. */
  path: string;
  /** The middle of the line, where a fork's label goes. */
  middle: Point;
}

/** How far apart the middles of two lines between the same templates lie. */
const BOW_SPACING = 36;
/** Room between a box and the end of a line, so the arrowhead's tip stays visible. */
const END_GAP = 3;

export function networkLines(edges: readonly GraphEdge[], positions: Positions): NetworkLine[] {
  return edges.flatMap((edge) => {
    const from = positions.get(edge.from);
    const to = positions.get(edge.to);
    const together = edges.filter((other) => pairKey(other) === pairKey(edge));
    const bow = (together.indexOf(edge) - (together.length - 1) / 2) * BOW_SPACING;
    return from === undefined || to === undefined ? [] : [lineOf(edge, { from, to }, bow)];
  });
}

/** The same key for both directions between two templates. */
function pairKey(edge: GraphEdge): string {
  return JSON.stringify([edge.from, edge.to].sort());
}

function lineOf(edge: GraphEdge, ends: { from: Point; to: Point }, bow: number): NetworkLine {
  const control = controlPoint(edge, ends, bow);
  const start = boxExit(ends.from, control, 0);
  const end = boxExit(ends.to, control, END_GAP);
  if (bow === 0) {
    return { edge, path: `M ${start.x} ${start.y} L ${end.x} ${end.y}`, middle: halfway(start, end) };
  }
  const path = `M ${start.x} ${start.y} Q ${control.x} ${control.y} ${end.x} ${end.y}`;
  return { edge, path, middle: halfway(halfway(start, control), halfway(control, end)) };
}

/**
 * The curve's control point: twice `bow` to one side of the centres' middle, so the curve's middle lies `bow` aside.
 * The side is taken from the pair in name order, so the two lines of a loop bow apart, not onto each other.
 */
function controlPoint(edge: GraphEdge, ends: { from: Point; to: Point }, bow: number): Point {
  const [first, second] = edge.from < edge.to ? [ends.from, ends.to] : [ends.to, ends.from];
  const length = Math.hypot(second.x - first.x, second.y - first.y) || 1;
  const normal = { x: -(second.y - first.y) / length, y: (second.x - first.x) / length };
  const middle = halfway(ends.from, ends.to);
  return { x: middle.x + normal.x * bow * 2, y: middle.y + normal.y * bow * 2 };
}

/** Where the way from the box centred at `centre` towards `toward` leaves the box, plus `gap`. */
function boxExit(centre: Point, toward: Point, gap: number): Point {
  const dx = toward.x - centre.x;
  const dy = toward.y - centre.y;
  const length = Math.hypot(dx, dy);
  if (length === 0) {
    return centre;
  }
  const scale = Math.min(Math.abs(NODE_WIDTH / 2 / dx), Math.abs(NODE_HEIGHT / 2 / dy));
  const reach = Math.min(scale * length + gap, length);
  return { x: centre.x + (dx / length) * reach, y: centre.y + (dy / length) * reach };
}

function halfway(one: Point, other: Point): Point {
  return { x: (one.x + other.x) / 2, y: (one.y + other.y) / 2 };
}
