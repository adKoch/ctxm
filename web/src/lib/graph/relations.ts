// What a node's lines say, in words, for a screen reader (the drawing itself is hidden from it): the templates a node
// links and was forked from, and its problem.

import type { GraphEdge, GraphNode } from "./model";

export function relationsOf(node: GraphNode, edges: readonly GraphEdge[], nameOf: (key: string) => string): string {
  const targets = (kind: GraphEdge["kind"]) =>
    edges.filter((edge) => edge.from === node.key && edge.kind === kind).map((edge) => nameOf(edge.to));
  const parts = [
    listed("links", targets("link")),
    listed("forked from", targets("fork")),
    node.inLibrary ? "" : "not in the library",
    node.problem === null ? "" : `problem: ${node.problem}`,
  ];
  return parts.filter((part) => part !== "").join("; ") || "inherits from nothing";
}

function listed(what: string, names: readonly string[]): string {
  return names.length === 0 ? "" : `${what} ${names.join(", ")}`;
}
