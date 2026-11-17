// The library graph in pixels: a box per node, centred in its row, and a line per edge from the inheriting template
// to the one it inherits from: curves in the space between rows and, through a row it crosses, a straight run down a
// gap (`lanes.ts`), so no line passes behind a box. Positions are SVG attributes, never `style` (the page's CSP
// refuses inline style, `wiki/pages/web-ui/contract.md`).

import { GAP_X, GAP_Y, MARGIN, NODE_HEIGHT, NODE_WIDTH, type Point, rowTop } from "./geometry";
import { type Curve, labelPlaces } from "./labels";
import { type Pass, passesThroughRows, type Route } from "./lanes";
import type { EdgeKind, GraphEdge, GraphNode, LibraryGraph } from "./model";

export { NODE_HEIGHT, NODE_WIDTH } from "./geometry";

/** How far a fork is moved aside when the same two templates are also linked, so both lines show. */
const FORK_ASIDE = 14;

export interface PlacedNode extends GraphNode {
  x: number;
  y: number;
}

export interface DrawnEdge {
  from: string;
  to: string;
  kind: EdgeKind;
  /** The SVG path, ending at the box of the template inherited from. */
  path: string;
  /** Where the fork's label sits: on one of the line's curves, clear of the other labels and the boxes (`labels.ts`). */
  middle: { x: number; y: number };
}

export interface GraphDrawing {
  width: number;
  height: number;
  nodes: PlacedNode[];
  edges: DrawnEdge[];
}

interface EdgeRoute extends Route {
  edge: GraphEdge;
}

export function drawing(graph: LibraryGraph): GraphDrawing {
  const nodes = graph.nodes.map((node) => placeNode(node, graph));
  const width = 2 * MARGIN + graph.columns * NODE_WIDTH + Math.max(0, graph.columns - 1) * GAP_X;
  const height = 2 * MARGIN + graph.rows * NODE_HEIGHT + Math.max(0, graph.rows - 1) * GAP_Y;
  const routes = routesOf(graph.edges, nodes);
  const boxLefts = Array.from({ length: graph.rows }, (_, row) =>
    nodes.filter((node) => node.row === row).map((node) => node.x),
  );
  const passes = passesThroughRows(routes, boxLefts, width);
  const curves = routes.map((route, index) => curvesOf(route, passes[index] ?? []));
  const labels = forkLabels(routes, curves, nodes);
  const edges = routes.map((route, index) => {
    const lineCurves = curves[index] ?? [];
    return { ...route.edge, path: pathOf(lineCurves), middle: labels.get(index) ?? middleOf(lineCurves[0]) };
  });
  return { width, height, nodes, edges };
}

function placeNode(node: GraphNode, graph: LibraryGraph): PlacedNode {
  const inRow = graph.nodes.filter((other) => other.row === node.row).length;
  const centring = ((graph.columns - inRow) * (NODE_WIDTH + GAP_X)) / 2;
  const x = MARGIN + centring + node.column * (NODE_WIDTH + GAP_X);
  return { ...node, x, y: rowTop(node.row) };
}

function routesOf(edges: readonly GraphEdge[], nodes: readonly PlacedNode[]): EdgeRoute[] {
  const byKey = new Map(nodes.map((node) => [node.key, node]));
  const linked = new Set(edges.filter((edge) => edge.kind === "link").map((edge) => `${edge.from}\n${edge.to}`));
  return edges.flatMap((edge) => {
    const from = byKey.get(edge.from);
    const to = byKey.get(edge.to);
    if (from === undefined || to === undefined) {
      return [];
    }
    const aside = edge.kind === "fork" && linked.has(`${edge.from}\n${edge.to}`) ? FORK_ASIDE : 0;
    return [{ edge, ...ends(from, to, aside) }];
  });
}

/** From the edge of the inheriting box that faces the other box to the facing edge of the one inherited from. */
function ends(from: PlacedNode, to: PlacedNode, aside: number): Route {
  const downwards = to.y > from.y;
  const start = { x: from.x + NODE_WIDTH / 2 + aside, y: downwards ? from.y + NODE_HEIGHT : from.y };
  const end = { x: to.x + NODE_WIDTH / 2 + aside, y: downwards ? to.y : to.y + NODE_HEIGHT };
  const step = downwards ? 1 : -1;
  const between: number[] = [];
  for (let row = from.row + step; row !== to.row; row += step) {
    between.push(row);
  }
  return { start, end, between };
}

/** Each curve stays in the space between two rows; between two curves the line runs straight down a gap. */
function curvesOf(route: Route, passes: readonly Pass[]): Curve[] {
  const starts = [route.start, ...passes.map((pass) => pass.exit)];
  const ends = [...passes.map((pass) => pass.entry), route.end];
  return starts.map((from, index) => ({ from, to: ends[index] ?? route.end }));
}

/** Each fork's label place, by the index of its route. */
function forkLabels(
  routes: readonly EdgeRoute[],
  curves: readonly Curve[][],
  nodes: readonly PlacedNode[],
): Map<number, Point> {
  const forks = routes.flatMap((route, index) => (route.edge.kind === "fork" ? [index] : []));
  const places = labelPlaces(
    forks.map((index) => curves[index] ?? []),
    nodes,
  );
  return new Map(places.map((place, index) => [forks[index] ?? -1, place]));
}

function pathOf(curves: readonly Curve[]): string {
  const first = curves[0]?.from ?? { x: 0, y: 0 };
  const parts = curves.map(
    (curve, index) => `${index === 0 ? "" : `L ${curve.from.x} ${curve.from.y} `}${cubic(curve)}`,
  );
  return `M ${first.x} ${first.y} ${parts.join(" ")}`;
}

/** Leaves and arrives upright (`labels.ts` finds points on it). */
function cubic({ from, to }: Curve): string {
  const half = (to.y - from.y) / 2;
  return `C ${from.x} ${from.y + half}, ${to.x} ${to.y - half}, ${to.x} ${to.y}`;
}

/** The middle of a curve is the middle of its two ends. */
function middleOf(curve: Curve | undefined): Point {
  return curve === undefined
    ? { x: 0, y: 0 }
    : { x: (curve.from.x + curve.to.x) / 2, y: (curve.from.y + curve.to.y) / 2 };
}
