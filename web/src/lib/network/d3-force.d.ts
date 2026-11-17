// The part of d3-force (ADR-021) the network uses. The package ships no types; this declares only what `layout.ts`
// calls, so the only dependency stays d3-force itself (no `@types/d3-force`). Reference: the d3-force 3.0.0 README.

declare module "d3-force" {
  export interface SimulationNodeDatum {
    index?: number;
    x?: number;
    y?: number;
    vx?: number;
    vy?: number;
    /** A fixed position: the simulation keeps the node there while set. */
    fx?: number | null;
    fy?: number | null;
  }

  export interface SimulationLinkDatum<Node extends SimulationNodeDatum> {
    source: string | Node;
    target: string | Node;
  }

  export interface Force<Node extends SimulationNodeDatum> {
    (alpha: number): void;
    initialize?(nodes: Node[], random: () => number): void;
  }

  export interface Simulation<Node extends SimulationNodeDatum> {
    tick(iterations?: number): this;
    restart(): this;
    stop(): this;
    nodes(): Node[];
    alpha(): number;
    alpha(alpha: number): this;
    alphaMin(): number;
    alphaDecay(): number;
    alphaTarget(target: number): this;
    force(name: string, force: Force<Node> | null): this;
    on(type: "tick" | "end", listener: (() => void) | null): this;
  }

  export function forceSimulation<Node extends SimulationNodeDatum>(nodes?: Node[]): Simulation<Node>;

  export interface ForceLink<Node extends SimulationNodeDatum> extends Force<Node> {
    id(id: (node: Node) => string): this;
    distance(distance: number): this;
  }
  export function forceLink<Node extends SimulationNodeDatum>(links: SimulationLinkDatum<Node>[]): ForceLink<Node>;

  export interface ForceManyBody<Node extends SimulationNodeDatum> extends Force<Node> {
    strength(strength: number): this;
  }
  export function forceManyBody<Node extends SimulationNodeDatum>(): ForceManyBody<Node>;

  export interface ForceCollide<Node extends SimulationNodeDatum> extends Force<Node> {
    iterations(iterations: number): this;
  }
  export function forceCollide<Node extends SimulationNodeDatum>(radius: number): ForceCollide<Node>;

  export interface ForcePosition<Node extends SimulationNodeDatum> extends Force<Node> {
    strength(strength: number): this;
  }
  export function forceX<Node extends SimulationNodeDatum>(x: number): ForcePosition<Node>;
  export function forceY<Node extends SimulationNodeDatum>(y: number): ForcePosition<Node>;
}
