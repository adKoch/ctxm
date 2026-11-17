// The library network's layout, lines and dragging (REQ-008 §2.4, §2a.4; ADR-021): the same picture for the same
// library, boxes clear of each other, lines that end outside their boxes and bow apart when they share two
// templates, and a drag that moves a box and its neighbours.

import { describe, expect, it } from "vitest";
import type { Ancestor, TemplateSummary } from "../src/lib/api/types.ts";
import { NODE_HEIGHT, NODE_WIDTH, type Point } from "../src/lib/graph/geometry.ts";
import { libraryGraph } from "../src/lib/graph/model.ts";
import { networkLines } from "../src/lib/network/edges.ts";
import { NETWORK_MARGIN, networkLayout, type Positions } from "../src/lib/network/layout.ts";
import { NetworkMotion } from "../src/lib/network/motion.ts";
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

function direct(name: string, inLibrary = true): Ancestor {
  return { kind: "direct", template: label(name), inLibrary };
}

function forked(name: string): Ancestor {
  return { kind: "forked", template: label(name), commit: label("3f2c1a9"), inLibrary: true };
}

/** A chain, a diamond, a fork that also links its source, a missing link and a template linking nothing. */
const LIBRARY = [
  template("base"),
  template("left", [direct("base")]),
  template("right", [direct("base")]),
  template("join", [direct("left"), direct("right")]),
  template("copy", [forked("join"), direct("join")]),
  template("orphan", [direct("gone", false)]),
  template("alone"),
];

function at(positions: Positions, key: string): Point {
  const point = positions.get(key);
  if (point === undefined) {
    throw new Error(`no position for ${key}`);
  }
  return point;
}

function overlaps(one: Point, other: Point): boolean {
  return Math.abs(one.x - other.x) < NODE_WIDTH && Math.abs(one.y - other.y) < NODE_HEIGHT;
}

describe("the network's layout", () => {
  it("settles the same library into the same picture every time, the animation ending on it", () => {
    const first = networkLayout(libraryGraph(LIBRARY));
    const second = networkLayout(libraryGraph(LIBRARY));

    expect(second.settled).toEqual(first.settled);
    expect(first.frames.at(-1)).toEqual(first.settled);
    expect(first.frames.length).toBeGreaterThan(10);
  });

  it("places every template once, inside the margin, with no box over another", () => {
    const layout = networkLayout(libraryGraph(LIBRARY));
    const centres = [...layout.settled.values()];

    expect([...layout.settled.keys()].sort()).toEqual([
      "alone",
      "base",
      "copy",
      "gone",
      "join",
      "left",
      "orphan",
      "right",
    ]);
    for (const centre of centres) {
      expect(centre.x - NODE_WIDTH / 2).toBeGreaterThanOrEqual(NETWORK_MARGIN - 0.001);
      expect(centre.y + NODE_HEIGHT / 2).toBeLessThanOrEqual(layout.height - NETWORK_MARGIN + 0.001);
      expect(centres.filter((other) => other !== centre && overlaps(centre, other))).toEqual([]);
    }
  });
});

describe("the network's lines", () => {
  it("ends each line outside both its boxes", () => {
    const graph = libraryGraph(LIBRARY);
    const { settled } = networkLayout(graph);

    for (const line of networkLines(graph.edges, settled)) {
      const [start, end] = endsOf(line.path);
      expect(insideBox(start, at(settled, line.edge.from), -0.5)).toBe(false);
      expect(insideBox(end, at(settled, line.edge.to), -0.5)).toBe(false);
    }
  });

  it("bows a link and a fork between the same two templates apart, each with its own middle", () => {
    const graph = libraryGraph(LIBRARY);
    const lines = networkLines(graph.edges, networkLayout(graph).settled);
    const between = lines.filter((line) => line.edge.from === "copy" && line.edge.to === "join");

    expect(between.map((line) => line.edge.kind).sort()).toEqual(["fork", "link"]);
    expect(between.every((line) => line.path.includes(" Q "))).toBe(true);
    const [one, other] = between.map((line) => line.middle);
    expect(Math.hypot((one?.x ?? 0) - (other?.x ?? 0), (one?.y ?? 0) - (other?.y ?? 0))).toBeGreaterThan(20);
  });
});

describe("dragging a template", () => {
  it("moves it where it is dropped and its neighbours after it, with less motion all at once on the drop", () => {
    const graph = libraryGraph(LIBRARY);
    const layout = networkLayout(graph);
    let shown: Positions = layout.settled;
    const motion = new NetworkMotion({ layout, edges: graph.edges, reduced: true, show: (next) => (shown = next) });
    const target = { x: at(layout.settled, "join").x + 300, y: at(layout.settled, "join").y + 200 };

    motion.grab("join");
    motion.drag("join", target);
    expect(at(shown, "join")).toEqual(target);
    expect(at(shown, "copy")).toEqual(at(layout.settled, "copy"));
    motion.drop();

    expect(at(shown, "join")).toEqual(target);
    expect(at(shown, "copy")).not.toEqual(at(layout.settled, "copy"));
    expect(networkLayout(graph).settled).toEqual(layout.settled);
  });
});

/** The first and last points of a line's path. */
function endsOf(path: string): [Point, Point] {
  const numbers = path.match(/-?[\d.]+(e-?\d+)?/g)?.map(Number) ?? [];
  return [
    { x: numbers[0] ?? Number.NaN, y: numbers[1] ?? Number.NaN },
    { x: numbers.at(-2) ?? Number.NaN, y: numbers.at(-1) ?? Number.NaN },
  ];
}

function insideBox(point: Point, centre: Point, slack: number): boolean {
  return (
    Math.abs(point.x - centre.x) < NODE_WIDTH / 2 + slack && Math.abs(point.y - centre.y) < NODE_HEIGHT / 2 + slack
  );
}
