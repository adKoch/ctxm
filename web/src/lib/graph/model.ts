// The library as a graph (REQ-007 §2.4, §2a.4–2a.6): every template once, plus each missing template a lineage names,
// with an edge from a template to each template it links or was forked from. Built from the lineages the API already
// answers (no API change, §3): a direct ancestor is a link, a forked one a fork, and an indirect one is the link of
// its `via` template. Where each node goes: `rows.ts`.

import type { Ancestor, Label, TemplateSummary } from "../api/types";
import { placed } from "./rows";

export type EdgeKind = "link" | "fork";

export interface GraphNode {
  /** The raw name: one node per name. */
  key: string;
  name: Label;
  /** False for a template a lineage names that the library does not hold. */
  inLibrary: boolean;
  /** The template's own problem, else its lineage's (a missing link, a loop); null without one. */
  problem: string | null;
  /** 0 is the top row: templates that inherit from nothing in the graph. */
  row: number;
  /** The place in its row, from 0. */
  column: number;
}

export type UnplacedNode = Omit<GraphNode, "row" | "column">;

export interface GraphEdge {
  /** The inheriting template's key. */
  from: string;
  /** The key of the template it links or was forked from. */
  to: string;
  kind: EdgeKind;
}

export interface LibraryGraph {
  /** In reading order: by row, then by column. */
  nodes: GraphNode[];
  edges: GraphEdge[];
  /** The number of nodes in the widest row. */
  columns: number;
  rows: number;
}

export function libraryGraph(templates: readonly TemplateSummary[]): LibraryGraph {
  const graph = new GraphBuilder(templates);
  for (const template of templates) {
    for (const ancestor of template.lineage?.ancestors ?? []) {
      graph.inherit(template.name, ancestor);
    }
  }
  return placed([...graph.nodes.values()], graph.edges);
}

class GraphBuilder {
  readonly nodes = new Map<string, UnplacedNode>();
  readonly edges: GraphEdge[] = [];
  readonly #edgeIds = new Set<string>();

  constructor(templates: readonly TemplateSummary[]) {
    for (const { name, problem, lineage } of templates) {
      this.nodes.set(name.raw, { key: name.raw, name, inLibrary: true, problem: problem ?? lineage?.problem ?? null });
    }
  }

  /** Adds the edge an ancestor of `template` stands for, and the ancestor's node if the library does not list it. */
  inherit(template: Label, ancestor: Ancestor): void {
    const to = ancestor.template;
    if (!this.nodes.has(to.raw)) {
      this.nodes.set(to.raw, { key: to.raw, name: to, inLibrary: ancestor.inLibrary, problem: null });
    }
    const from = ancestor.kind === "indirect" ? ancestor.via : template;
    const kind = ancestor.kind === "forked" ? "fork" : "link";
    const id = JSON.stringify([from.raw, to.raw, kind]);
    if (from.raw !== to.raw && !this.#edgeIds.has(id)) {
      this.#edgeIds.add(id);
      this.edges.push({ from: from.raw, to: to.raw, kind });
    }
  }
}
