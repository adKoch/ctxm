// Where each node of the library graph goes (REQ-007 §2a.4): bases in the top row, each template one row below the
// lowest template it inherits from, so it is below all of them. A link loop cannot be ordered so: the link that
// closes it, met last in name order, is not counted for the rows (it is still drawn). In a row, the top one by name,
// every other by the mean place of its parents above (fewer crossing lines), then by name. A template the library
// does not hold is no base: it sits just above the highest template naming it, so its line crosses no row.

import { compareNames } from "../sorting/inherited";
import type { GraphEdge, GraphNode, LibraryGraph, UnplacedNode } from "./model";

export function placed(unplaced: readonly UnplacedNode[], edges: GraphEdge[]): LibraryGraph {
  const rowOf = rowsOf(
    unplaced.map((node) => node.key),
    edges,
  );
  for (const node of unplaced.filter((each) => !each.inLibrary)) {
    rowOf.set(node.key, rowAboveChildren(node.key, edges, rowOf));
  }
  const byRow = keysByRow(rowOf);
  const columnOf = columnsOf(byRow, edges);
  const nodes: GraphNode[] = unplaced
    .map((node) => ({ ...node, row: rowOf.get(node.key) ?? 0, column: columnOf.get(node.key) ?? 0 }))
    .sort((one, other) => one.row - other.row || one.column - other.column);
  return { nodes, edges, columns: Math.max(0, ...byRow.map((row) => row.length)), rows: byRow.length };
}

function rowsOf(keys: readonly string[], edges: readonly GraphEdge[]): Map<string, number> {
  const parents = new Map<string, string[]>(keys.map((key) => [key, []]));
  for (const edge of edges) {
    parents.get(edge.from)?.push(edge.to);
  }
  const rows = new Map<string, number>();
  const walking = new Set<string>();
  const rowOf = (key: string): number => {
    const known = rows.get(key);
    if (known !== undefined) {
      return known;
    }
    walking.add(key);
    const below = (parents.get(key) ?? []).filter((parent) => !walking.has(parent)).map((parent) => rowOf(parent) + 1);
    walking.delete(key);
    rows.set(key, Math.max(0, ...below));
    return Math.max(0, ...below);
  };
  for (const key of [...keys].sort(compareNames)) {
    rowOf(key);
  }
  return rows;
}

/** One row above the highest template naming `key`: a missing template names nothing, so it has no parent to follow. */
function rowAboveChildren(key: string, edges: readonly GraphEdge[], rowOf: ReadonlyMap<string, number>): number {
  const childRows = edges.filter((edge) => edge.to === key).map((edge) => rowOf.get(edge.from) ?? 1);
  const highest = Math.min(...childRows);
  return Number.isFinite(highest) ? Math.max(0, highest - 1) : 0;
}

/** The keys of each row, from the top; every row up to the lowest holds one, as each sits one below a parent. */
function keysByRow(rowOf: ReadonlyMap<string, number>): string[][] {
  const rows = Math.max(-1, ...rowOf.values()) + 1;
  return Array.from({ length: rows }, (_, row) => [...rowOf.keys()].filter((key) => rowOf.get(key) === row));
}

function columnsOf(byRow: readonly string[][], edges: readonly GraphEdge[]): Map<string, number> {
  const columns = new Map<string, number>();
  for (const row of byRow) {
    const keys = [...row];
    const pull = new Map(keys.map((key) => [key, meanParentColumn(key, edges, columns)]));
    keys.sort((one, other) => (pull.get(one) ?? 0) - (pull.get(other) ?? 0) || compareNames(one, other));
    for (const [column, key] of keys.entries()) {
      columns.set(key, column);
    }
  }
  return columns;
}

/** The mean place of the parents already placed; a node with none goes after those with some. */
function meanParentColumn(key: string, edges: readonly GraphEdge[], columns: ReadonlyMap<string, number>): number {
  const parentColumns = edges.flatMap((edge) => {
    const column = edge.from === key ? columns.get(edge.to) : undefined;
    return column === undefined ? [] : [column];
  });
  if (parentColumns.length === 0) {
    return Number.POSITIVE_INFINITY;
  }
  return parentColumns.reduce((sum, column) => sum + column, 0) / parentColumns.length;
}
