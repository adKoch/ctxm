// The library graph's model (REQ-007 §2.4, §2a.4): each template once, an edge per link and fork, missing templates
// as nodes, bases on top and each template below everything it inherits from, a loop still drawn.

import { describe, expect, it } from "vitest";
import type { Ancestor, TemplateSummary } from "../src/lib/api/types.ts";
import { drawing } from "../src/lib/graph/drawing.ts";
import { type LibraryGraph, libraryGraph } from "../src/lib/graph/model.ts";
import { label } from "../stub/names.ts";

function template(name: string, ancestors: Ancestor[] = [], problem: string | null = null): TemplateSummary {
  return { name: label(name), description: null, madeByCopy: false, problem: null, lineage: { ancestors, problem } };
}

function direct(name: string, inLibrary = true): Ancestor {
  return { kind: "direct", template: label(name), inLibrary };
}

function indirect(name: string, via: string): Ancestor {
  return { kind: "indirect", template: label(name), via: label(via), inLibrary: true };
}

function forked(name: string, inLibrary = true): Ancestor {
  return { kind: "forked", template: label(name), commit: label("3f2c1a9"), inLibrary };
}

function rowOf(graph: LibraryGraph, key: string): number {
  return graph.nodes.find((node) => node.key === key)?.row ?? -1;
}

const CHAIN_AND_FORK = [
  template("agents-base"),
  template("agents-metawork", [direct("agents-base")]),
  template("coding", [direct("agents-metawork"), indirect("agents-base", "agents-metawork")]),
  template("my-coding", [forked("coding")]),
];

describe("the library graph", () => {
  it("draws each template once, with an edge for each link and fork, an indirect one as its via's link", () => {
    const graph = libraryGraph(CHAIN_AND_FORK);

    expect(graph.nodes.map((node) => node.key).sort()).toEqual([
      "agents-base",
      "agents-metawork",
      "coding",
      "my-coding",
    ]);
    expect(graph.edges).toEqual([
      { from: "agents-metawork", to: "agents-base", kind: "link" },
      { from: "coding", to: "agents-metawork", kind: "link" },
      { from: "my-coding", to: "coding", kind: "fork" },
    ]);
  });

  it("puts bases on top and each template below everything it inherits from, a diamond too", () => {
    const graph = libraryGraph([
      template("deep", [direct("base"), direct("join"), indirect("left", "join"), indirect("right", "join")]),
      template("join", [direct("left"), direct("right"), indirect("base", "left")]),
      template("right", [direct("base")]),
      template("left", [direct("base")]),
      template("base"),
    ]);

    expect(["base", "left", "right", "join", "deep"].map((key) => rowOf(graph, key))).toEqual([0, 1, 1, 2, 3]);
    expect(graph.nodes.map((node) => node.key)).toEqual(["base", "left", "right", "join", "deep"]);
  });

  it("adds a missing template as a node not in the library, and keeps the lineage's problem", () => {
    const problem = "template `a` links `gone`, which does not exist";
    const graph = libraryGraph([
      template("a", [direct("gone", false)], problem),
      template("b", [forked("old", false)]),
    ]);

    const missing = graph.nodes.filter((node) => !node.inLibrary).map((node) => node.key);
    expect(missing.sort()).toEqual(["gone", "old"]);
    expect(graph.nodes.find((node) => node.key === "a")?.problem).toBe(problem);
    expect(rowOf(graph, "gone")).toBe(0);
    expect(rowOf(graph, "a")).toBe(1);
  });

  it("puts a missing template just above the highest template naming it, not in the top row", () => {
    const graph = libraryGraph([
      template("base"),
      template("middle", [direct("base")]),
      template("copy", [direct("middle"), indirect("base", "middle"), forked("gone", false)]),
    ]);

    expect(rowOf(graph, "copy")).toBe(2);
    expect(rowOf(graph, "gone")).toBe(1);
  });

  it("draws both links of a loop and still places every template", () => {
    const cycle = "templates link in a cycle: a -> b -> a";
    const graph = libraryGraph([template("a", [direct("b")], cycle), template("b", [direct("a")], cycle)]);

    expect(graph.edges.map((edge) => `${edge.from}>${edge.to}`)).toEqual(["a>b", "b>a"]);
    expect(new Set(graph.nodes.map((node) => node.row))).toEqual(new Set([0, 1]));
  });

  it("lists a template linked and forked from with both lines, the fork moved aside", () => {
    const graph = libraryGraph([template("base"), template("both", [direct("base"), forked("base")])]);
    const [link, fork] = drawing(graph).edges;

    expect([link?.kind, fork?.kind]).toEqual(["link", "fork"]);
    expect(link?.path).not.toBe(fork?.path);
  });
});
