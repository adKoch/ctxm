// The forces of the library network (REQ-008 §2a.4; ADR-021): links pull templates together, every template pushes
// the others away, boxes keep clear of each other, and a weak pull to the centre keeps unlinked groups close, wider
// than tall so the network suits a screen. The settled layout and dragging share them, so a drag continues the same
// physics.

import { forceCollide, forceLink, forceManyBody, forceSimulation, forceX, forceY, type Simulation } from "d3-force";
import type { Point } from "../graph/geometry";
import type { GraphEdge } from "../graph/model";

export interface NetworkNode {
  /** The template's raw name, as the graph's node key. */
  key: string;
  x?: number;
  y?: number;
  vx?: number;
  vy?: number;
  fx?: number | null;
  fy?: number | null;
}

export type NetworkSimulation = Simulation<NetworkNode>;

const LINK_DISTANCE = 200;
const REPULSION = -600;
/** Half the box's width plus room: two boxes side by side never overlap. */
const COLLISION_RADIUS = 96;
const PULL_X = 0.05;
const PULL_Y = 0.12;

/** A stopped simulation of `nodes` and `edges`, pulled towards `centre`; d3-force seeds its own start and jitter. */
export function networkSimulation(nodes: NetworkNode[], edges: readonly GraphEdge[], centre: Point): NetworkSimulation {
  const links = edges.map((edge) => ({ source: edge.from, target: edge.to }));
  return forceSimulation(nodes)
    .stop()
    .force(
      "link",
      forceLink<NetworkNode>(links)
        .id((node) => node.key)
        .distance(LINK_DISTANCE),
    )
    .force("charge", forceManyBody<NetworkNode>().strength(REPULSION))
    .force("collide", forceCollide<NetworkNode>(COLLISION_RADIUS).iterations(2))
    .force("x", forceX<NetworkNode>(centre.x).strength(PULL_X))
    .force("y", forceY<NetworkNode>(centre.y).strength(PULL_Y));
}

/** The ticks d3-force runs from a full start until it rests (alpha below alphaMin): 300 with its defaults. */
export function ticksToRest(simulation: NetworkSimulation): number {
  return Math.ceil(Math.log(simulation.alphaMin()) / Math.log(1 - simulation.alphaDecay()));
}
