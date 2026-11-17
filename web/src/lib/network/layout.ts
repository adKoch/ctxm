// Where the network's templates settle (REQ-008 §2.4; ADR-021 decision 4): d3-force starts every node from its own
// fixed arrangement and jitters with its own seeded random source, and the simulation runs a fixed number of ticks,
// never by the clock. So the same library always settles into the same picture. The frames on the way are kept for
// the opening animation; showing them or not cannot change where the network ends.

import { NODE_HEIGHT, NODE_WIDTH, type Point } from "../graph/geometry";
import type { LibraryGraph } from "../graph/model";
import { type NetworkNode, networkSimulation, ticksToRest } from "./forces";

/** Each template's box centre, by its key. */
export type Positions = ReadonlyMap<string, Point>;

export interface NetworkLayout {
  /** Where the simulation rests, moved so the boxes start `NETWORK_MARGIN` from the top and left. */
  settled: Positions;
  /** The way there from the seeded start, a frame per few ticks, moved as `settled`; the last one is `settled`. */
  frames: Positions[];
  /** Room for the settled boxes and the margin around them. */
  width: number;
  height: number;
  /** Where the settled network's centre of pull lies, for a drag to keep pulling there. */
  centre: Point;
}

export const NETWORK_MARGIN = 24;
const TICKS_PER_FRAME = 4;

export function networkLayout(graph: LibraryGraph): NetworkLayout {
  const nodes: NetworkNode[] = graph.nodes.map((node) => ({ key: node.key }));
  const simulation = networkSimulation(nodes, graph.edges, { x: 0, y: 0 });
  const raw: Positions[] = [];
  const ticks = ticksToRest(simulation);
  for (let tick = 1; tick <= ticks; tick += 1) {
    simulation.tick();
    if (tick % TICKS_PER_FRAME === 0 || tick === ticks) {
      raw.push(positionsOf(nodes));
    }
  }
  return placedFrom(raw);
}

/** The nodes' current centres. */
export function positionsOf(nodes: readonly NetworkNode[]): Positions {
  return new Map(nodes.map((node) => [node.key, { x: node.x ?? 0, y: node.y ?? 0 }]));
}

/** The frames moved so the settled (last) frame's boxes start at the margin, and the room they take. */
function placedFrom(raw: readonly Positions[]): NetworkLayout {
  const last = raw.at(-1) ?? new Map<string, Point>();
  const centres = [...last.values()];
  const left = lowest(centres.map((centre) => centre.x)) - NODE_WIDTH / 2;
  const top = lowest(centres.map((centre) => centre.y)) - NODE_HEIGHT / 2;
  const shift = { x: NETWORK_MARGIN - left, y: NETWORK_MARGIN - top };
  const frames = raw.map((frame) => moved(frame, shift));
  const settled = frames.at(-1) ?? new Map<string, Point>();
  return { settled, frames, ...extentOf(settled), centre: shift };
}

/** The least of `values`; 0 for an empty library. */
function lowest(values: readonly number[]): number {
  return values.length === 0 ? 0 : Math.min(...values);
}

function moved(positions: Positions, shift: Point): Positions {
  return new Map([...positions].map(([key, { x, y }]) => [key, { x: x + shift.x, y: y + shift.y }]));
}

/** The room boxes centred at `positions` take, with the margin to the right and below. */
export function extentOf(positions: Positions): { width: number; height: number } {
  const centres = [...positions.values()];
  const right = Math.max(...centres.map((centre) => centre.x), 0) + NODE_WIDTH / 2;
  const bottom = Math.max(...centres.map((centre) => centre.y), 0) + NODE_HEIGHT / 2;
  return { width: right + NETWORK_MARGIN, height: bottom + NETWORK_MARGIN };
}
