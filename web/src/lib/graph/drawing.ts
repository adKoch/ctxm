// The library graph in pixels: a box per node, centred in its row, and a curve per edge from the inheriting template
// to the one it inherits from. Positions are SVG attributes, never `style` (the page's CSP refuses inline style,
// `wiki/pages/web-ui/contract.md`).

import type { EdgeKind, GraphNode, LibraryGraph } from "./model";

export const NODE_WIDTH = 176;
export const NODE_HEIGHT = 68;
const GAP_X = 32;
/** Room between rows for the curves and a fork's label. */
const GAP_Y = 64;
const MARGIN = 8;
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
  /** Where the fork's label sits: the middle of the curve. */
  middle: { x: number; y: number };
}

export interface GraphDrawing {
  width: number;
  height: number;
  nodes: PlacedNode[];
  edges: DrawnEdge[];
}

export function drawing(graph: LibraryGraph): GraphDrawing {
  const nodes = graph.nodes.map((node) => placeNode(node, graph));
  const byKey = new Map(nodes.map((node) => [node.key, node]));
  const linked = new Set(graph.edges.filter((edge) => edge.kind === "link").map((edge) => `${edge.from}\n${edge.to}`));
  const edges = graph.edges.flatMap((edge) => {
    const from = byKey.get(edge.from);
    const to = byKey.get(edge.to);
    if (from === undefined || to === undefined) {
      return [];
    }
    const aside = edge.kind === "fork" && linked.has(`${edge.from}\n${edge.to}`) ? FORK_ASIDE : 0;
    return [{ ...edge, ...curve(from, to, aside) }];
  });
  const width = 2 * MARGIN + graph.columns * NODE_WIDTH + Math.max(0, graph.columns - 1) * GAP_X;
  const height = 2 * MARGIN + graph.rows * NODE_HEIGHT + Math.max(0, graph.rows - 1) * GAP_Y;
  return { width, height, nodes, edges };
}

function placeNode(node: GraphNode, graph: LibraryGraph): PlacedNode {
  const inRow = graph.nodes.filter((other) => other.row === node.row).length;
  const centring = ((graph.columns - inRow) * (NODE_WIDTH + GAP_X)) / 2;
  const x = MARGIN + centring + node.column * (NODE_WIDTH + GAP_X);
  return { ...node, x, y: MARGIN + node.row * (NODE_HEIGHT + GAP_Y) };
}

/** From the edge of the inheriting box that faces the other box to the facing edge of the one inherited from. */
function curve(from: PlacedNode, to: PlacedNode, aside: number): Pick<DrawnEdge, "path" | "middle"> {
  const downwards = to.y > from.y;
  const start = { x: from.x + NODE_WIDTH / 2 + aside, y: downwards ? from.y + NODE_HEIGHT : from.y };
  const end = { x: to.x + NODE_WIDTH / 2 + aside, y: downwards ? to.y : to.y + NODE_HEIGHT };
  const bend = (end.y - start.y) / 2;
  const path = `M ${start.x} ${start.y} C ${start.x} ${start.y + bend}, ${end.x} ${end.y - bend}, ${end.x} ${end.y}`;
  return { path, middle: { x: (start.x + end.x) / 2, y: (start.y + end.y) / 2 } };
}
