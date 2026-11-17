// Dragging a template in the network (REQ-008 §2a.4, §2.4): the dragged box follows the pointer and stays where it is
// dropped, and its neighbours follow through the same forces the layout settled with. Nothing is kept: the next
// visit starts from the seeded layout again. With less motion asked for (§2a.5) the neighbours do not glide; they
// jump to where they rest when the box is dropped.

import { NODE_HEIGHT, NODE_WIDTH, type Point } from "../graph/geometry";
import type { GraphEdge } from "../graph/model";
import { type NetworkNode, type NetworkSimulation, networkSimulation } from "./forces";
import { NETWORK_MARGIN, type NetworkLayout, type Positions, positionsOf } from "./layout";

/** How warm the simulation stays while a box is held, as in d3-force's own drag example. */
const HELD_ALPHA = 0.3;
/** How warm a drop leaves it when the neighbours jump straight to rest. */
const DROPPED_ALPHA = 0.3;

export interface MotionOptions {
  layout: NetworkLayout;
  edges: readonly GraphEdge[];
  /** Whether the user asked for less motion: then nothing moves on its own between frames. */
  reduced: boolean;
  /** Gets every new set of positions. */
  show: (positions: Positions) => void;
}

export class NetworkMotion {
  readonly #nodes: NetworkNode[];
  readonly #simulation: NetworkSimulation;
  readonly #options: MotionOptions;

  constructor(options: MotionOptions) {
    this.#options = options;
    this.#nodes = [...options.layout.settled].map(([key, { x, y }]) => ({ key, x, y }));
    this.#simulation = networkSimulation(this.#nodes, options.edges, options.layout.centre).alpha(0);
    this.#simulation.on("tick", () => this.#publish());
  }

  /** Holds the template `key` where it is. */
  grab(key: string): void {
    const node = this.#node(key);
    node.fx = node.x;
    node.fy = node.y;
    if (!this.#options.reduced) {
      this.#simulation.alphaTarget(HELD_ALPHA).restart();
    }
  }

  /** Moves the held template's centre to `to`, kept inside the area's top and left margin. */
  drag(key: string, to: Point): void {
    const node = this.#node(key);
    node.fx = Math.max(to.x, NETWORK_MARGIN + NODE_WIDTH / 2);
    node.fy = Math.max(to.y, NETWORK_MARGIN + NODE_HEIGHT / 2);
    if (this.#options.reduced) {
      node.x = node.fx;
      node.y = node.fy;
      this.#publish();
    }
  }

  /** Lets go of the held template; it stays where it was dropped, the others come to rest around it. */
  drop(): void {
    if (this.#options.reduced) {
      this.#restAtOnce();
    } else {
      this.#simulation.alphaTarget(0);
    }
  }

  stop(): void {
    this.#simulation.stop();
  }

  #restAtOnce(): void {
    this.#simulation.alpha(DROPPED_ALPHA);
    while (this.#simulation.alpha() >= this.#simulation.alphaMin()) {
      this.#simulation.tick();
    }
    this.#publish();
  }

  /** Keeps every box inside the area's top and left margin, then shows where they are. */
  #publish(): void {
    for (const node of this.#nodes) {
      node.x = Math.max(node.x ?? 0, NETWORK_MARGIN + NODE_WIDTH / 2);
      node.y = Math.max(node.y ?? 0, NETWORK_MARGIN + NODE_HEIGHT / 2);
    }
    this.#options.show(positionsOf(this.#nodes));
  }

  #node(key: string): NetworkNode {
    const node = this.#nodes.find((each) => each.key === key);
    if (node === undefined) {
      throw new Error(`no template ${key} in the network`);
    }
    return node;
  }
}
