// The library graph's lines (DEF-007): no line passes behind a box other than its two ends, so each can be followed
// from its template to its source; lines sharing a gap between two boxes each run in their own lane.

import { describe, expect, it } from "vitest";
import type { Ancestor, TemplateSummary } from "../src/lib/api/types.ts";
import { type DrawnEdge, drawing, NODE_HEIGHT, NODE_WIDTH, type PlacedNode } from "../src/lib/graph/drawing.ts";
import { rowTop } from "../src/lib/graph/geometry.ts";
import { type GraphNode, type LibraryGraph, libraryGraph } from "../src/lib/graph/model.ts";
import { label } from "../stub/names.ts";

function template(name: string, ancestors: Ancestor[] = []): TemplateSummary {
  return {
    name: label(name),
    description: null,
    madeByCopy: false,
    problem: null,
    lineage: { ancestors, problem: null },
  };
}

function linking(name: string, inLibrary = true): Ancestor {
  return { kind: "direct", template: label(name), inLibrary };
}

function forkedFrom(name: string, inLibrary = true): Ancestor {
  return { kind: "forked", template: label(name), commit: label("3f2c1a9"), inLibrary };
}

/** The library DEF-007 was seen in (r06rc4-setup.sh): forklink, two rows below its sources, forks across a full row. */
const DEFECT_LIBRARY = [
  template("agents-base"),
  template("broken", [linking("no-such-template", false)]),
  template("dia-top"),
  template("loop-b", [linking("loop-a")]),
  template("plain"),
  template("src-a"),
  template("agents-metawork", [linking("agents-base")]),
  template("dia-left", [linking("dia-top")]),
  template("dia-right", [linking("dia-top")]),
  template("loop-a", [linking("loop-b")]),
  template("dangling", [linking("no-such-template", false)]),
  template("forked", [forkedFrom("src-a"), forkedFrom("src-gone", false)]),
  template("both", [linking("agents-metawork")]),
  template("coding", [linking("agents-metawork")]),
  template("game-code", [linking("agents-metawork")]),
  template("dia-bottom", [linking("dia-left"), linking("dia-right")]),
  template("forklink", [linking("agents-metawork"), forkedFrom("plain"), forkedFrom("src-a")]),
  template("codefork", [forkedFrom("coding")]),
];

type Sampled = { x: number; y: number };

/** Points along a path made of `M`, `C` and `L` commands, as `drawing` writes them. */
function pointsAlong(path: string): Sampled[] {
  const commands = path.match(/[MCL][^MCL]*/g) ?? [];
  const points: Sampled[] = [];
  for (const command of commands) {
    const numbers = (command.slice(1).match(/-?[\d.]+/g) ?? []).map(Number);
    const at = (index: number): Sampled => ({ x: numbers[2 * index] ?? 0, y: numbers[2 * index + 1] ?? 0 });
    const from = points.at(-1) ?? at(0);
    const controls = command[0] === "C" ? [from, at(0), at(1), at(2)] : [from, at(0)];
    for (let step = 1; step <= 40; step++) {
      points.push(bezier(controls, step / 40));
    }
  }
  return points;
}

function bezier(controls: Sampled[], t: number): Sampled {
  if (controls.length === 1) {
    return controls[0] as Sampled;
  }
  const next = controls.slice(1).map((point, index) => {
    const before = controls[index] as Sampled;
    return { x: before.x + (point.x - before.x) * t, y: before.y + (point.y - before.y) * t };
  });
  return bezier(next, t);
}

function inside(point: Sampled, box: PlacedNode): boolean {
  const within = (value: number, low: number, size: number): boolean => value > low + 1 && value < low + size - 1;
  return within(point.x, box.x, NODE_WIDTH) && within(point.y, box.y, NODE_HEIGHT);
}

function boxesBehind(edge: DrawnEdge, nodes: readonly PlacedNode[]): string[] {
  const others = nodes.filter((node) => node.key !== edge.from && node.key !== edge.to);
  const points = pointsAlong(edge.path);
  return others.filter((box) => points.some((point) => inside(point, box))).map((box) => box.key);
}

describe("the library graph's lines", () => {
  it("never pass behind a box other than their two ends", () => {
    const drawn = drawing(libraryGraph(DEFECT_LIBRARY));

    const behind = drawn.edges.flatMap((edge) =>
      boxesBehind(edge, drawn.nodes).map((box) => `${edge.from} > ${edge.to} behind ${box}`),
    );

    expect(drawn.edges.filter((edge) => edge.from === "forklink" && edge.kind === "fork")).toHaveLength(2);
    expect(behind).toEqual([]);
  });

  it("label each fork on its own line, apart from every other label and box", () => {
    const drawn = drawing(libraryGraph(DEFECT_LIBRARY));
    const labels = drawn.edges.filter((edge) => edge.kind === "fork").map((edge) => edge.middle);
    const clash = labels.filter((one, index) =>
      labels.slice(index + 1).some((other) => Math.abs(one.x - other.x) < 52 && Math.abs(one.y - other.y) < 18),
    );
    const onABox = labels.filter((label) => drawn.nodes.some((box) => inside(label, box)));

    expect(labels).toHaveLength(5);
    expect(clash).toEqual([]);
    expect(onABox).toEqual([]);
  });

  it("go round a box even with one template per row, a loop's closing link too", () => {
    const drawn = drawing(
      libraryGraph([template("a", [linking("b")]), template("b", [linking("c")]), template("c", [linking("a")])]),
    );

    expect(drawn.edges.flatMap((edge) => boxesBehind(edge, drawn.nodes))).toEqual([]);
  });

  it("run in separate lanes when several cross a row through the same gap", () => {
    const drawn = drawing(
      libraryGraph([
        template("top"),
        template("left", [linking("top")]),
        template("right", [linking("top")]),
        template("low", [linking("left"), forkedFrom("top")]),
        template("lower", [linking("low"), forkedFrom("top")]),
      ]),
    );
    const rowMiddle = rowTop(1) + NODE_HEIGHT / 2;
    const forks = drawn.edges.filter((edge) => edge.kind === "fork").map((edge) => pointsAlong(edge.path));
    const crossingRowOne = forks.map((points) => points.find((point) => Math.abs(point.y - rowMiddle) < 2)?.x);

    expect(drawn.edges.flatMap((edge) => boxesBehind(edge, drawn.nodes))).toEqual([]);
    expect(new Set(crossingRowOne).size).toBe(2);
  });

  it("get their own lanes beside the widest row, apart from each other, the boxes and the edge", () => {
    const drawn = drawing(besideTheWidestRow());
    const rowMiddle = rowTop(1) + NODE_HEIGHT / 2;
    const forks = drawn.edges.filter((edge) => edge.kind === "fork").map((edge) => pointsAlong(edge.path));
    const lanes = forks.map((points) => points.find((point) => Math.abs(point.y - rowMiddle) < 2)?.x ?? 0);
    const lastBox = Math.max(...drawn.nodes.filter((node) => node.row === 1).map((node) => node.x + NODE_WIDTH));

    expect(lanes).toHaveLength(2);
    expect(Math.abs((lanes[0] ?? 0) - (lanes[1] ?? 0))).toBeGreaterThanOrEqual(8);
    expect(Math.min(...lanes) - lastBox).toBeGreaterThanOrEqual(8);
    expect(drawn.width - Math.max(...lanes)).toBeGreaterThanOrEqual(8);
  });

  it("join two boxes of one row without looping", () => {
    const drawn = drawing({
      nodes: [placedNode("a", 0, 0), placedNode("b", 0, 1)],
      edges: [{ from: "a", to: "b", kind: "link" }],
      columns: 2,
      rows: 1,
    });

    expect(drawn.edges.map((edge) => edge.path.startsWith("M "))).toEqual([true]);
  });
});

function placedNode(key: string, row: number, column: number): GraphNode {
  return { key, name: label(key), inLibrary: true, problem: null, row, column };
}

/** Three boxes a row; the right-hand templates of rows 2 and 3 link and fork the one of row 0, the forks moved aside
 * towards the right edge, so both cross the full row 1 beside it. */
function besideTheWidestRow(): LibraryGraph {
  const nodes = [0, 1, 2, 3].flatMap((row) => [0, 1, 2].map((column) => placedNode(`n${row}${column}`, row, column)));
  const edges = ["n22", "n32"].flatMap((from) =>
    (["link", "fork"] as const).map((kind) => ({ from, to: "n02", kind })),
  );
  return { nodes, edges, columns: 3, rows: 4 };
}
