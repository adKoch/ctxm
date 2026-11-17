// The outline's model (REQ-008 §2a.1–2a.3, amendment 1): bases as roots, each template under what it links or was
// forked from, with its whole branch under each parent, missing templates as roots, a loop that ends, the sort and the
// filter.

import { describe, expect, it } from "vitest";
import type { Ancestor, TemplateSummary } from "../src/lib/api/types.ts";
import { filteredOutline, type ShownNode } from "../src/lib/outline/filtered.ts";
import { libraryOutline, type OutlineNode } from "../src/lib/outline/model.ts";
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

/** Each line as `depth name [marks]`, in reading order. */
function lines(nodes: readonly (OutlineNode | ShownNode)[], depth = 0): string[] {
  return nodes.flatMap((node) => [
    `${"  ".repeat(depth)}${node.key}${marks(node)}`,
    ...lines(node.children, depth + 1),
  ]);
}

function marks(node: OutlineNode | ShownNode): string {
  const marked = [
    node.forked ? "forked" : "",
    node.inLibrary ? "" : "missing",
    node.problem === null ? "" : "problem",
    "matches" in node && !node.matches ? "path" : "",
  ].filter((mark) => mark !== "");
  return marked.length === 0 ? "" : ` [${marked.join(", ")}]`;
}

const CHAIN = [
  template("ctxm"),
  template("agents-base", [direct("ctxm")]),
  template("agents-metawork", [direct("agents-base"), indirect("ctxm", "agents-base")]),
  template("coding", [direct("agents-metawork"), indirect("agents-base", "agents-metawork")]),
  template("my-coding", [forked("coding")]),
];

describe("the library outline", () => {
  it("nests a chain under its base and a forked template under its source, with its pill", () => {
    expect(lines(libraryOutline(CHAIN, "name"))).toEqual([
      "ctxm",
      "  agents-base",
      "    agents-metawork",
      "      coding",
      "        my-coding [forked]",
    ]);
  });

  it("shows a template with two parents under both in the same way, its whole branch each time", () => {
    const outline = libraryOutline(
      [template("a"), template("b"), template("both", [direct("a"), direct("b")]), template("c", [direct("both")])],
      "name",
    );

    expect(lines(outline)).toEqual(["a", "  both", "    c", "b", "  both", "    c"]);
  });

  it("gives every line a place of its own, its names from the root down", () => {
    const outline = libraryOutline(
      [template("a"), template("b c"), template("both", [direct("a"), direct("b c")]), template("d", [direct("both")])],
      "name",
    );
    const places = (nodes: readonly OutlineNode[]): string[] =>
      nodes.flatMap((node) => [node.place, ...places(node.children)]);

    expect(places(outline)).toEqual(["a", "a/both", "a/both/d", "b%20c", "b%20c/both", "b%20c/both/d"]);
  });

  it("keeps a matching template that shows twice at both places, each with its path", () => {
    const outline = libraryOutline(
      [template("a"), template("b"), template("both", [direct("a"), direct("b")]), template("c", [direct("both")])],
      "name",
    );

    expect(lines(filteredOutline(outline, "both"))).toEqual(["a [path]", "  both", "b [path]", "  both"]);
  });

  it("puts a missing template at the top, not in the library, and keeps the problem of who links it", () => {
    const problem = "template `a` links `gone`, which does not exist";
    const outline = libraryOutline(
      [template("a", [direct("gone", false)], problem), template("b", [forked("old", false)])],
      "name",
    );

    expect(lines(outline)).toEqual(["gone [missing]", "  a [problem]", "old [missing]", "  b [forked]"]);
  });

  it("shows a link loop once, with its problem, and what links into it under it", () => {
    const cycle = "templates link in a cycle: a -> b -> a";
    const outline = libraryOutline(
      [template("a", [direct("b")], cycle), template("b", [direct("a")], cycle), template("c", [direct("a")], cycle)],
      "name",
    );

    expect(lines(outline)).toEqual(["a [problem]", "  b [problem]", "  c [problem]"]);
  });

  it("sorts a loop's root among the bases, and shows what links into the loop under both its parents", () => {
    const cycle = "templates link in a cycle: a -> b -> a";
    const outline = libraryOutline(
      [
        template("x", [direct("gone", false), direct("a"), indirect("b", "a")], "template `x` links `gone`"),
        template("a", [direct("b")], cycle),
        template("b", [direct("a")], cycle),
      ],
      "fewest",
    );

    expect(lines(outline)).toEqual([
      "a [problem]",
      "  b [problem]",
      "  x [problem]",
      "gone [missing]",
      "  x [problem]",
    ]);
  });

  it("orders roots and children by the sort choice", () => {
    const library = [
      template("base"),
      template("z-one", [direct("base")]),
      template("a-two", [direct("base"), direct("z-one")]),
    ];

    expect(lines(libraryOutline(library, "name"))).toEqual(["base", "  a-two", "  z-one", "    a-two"]);
    expect(lines(libraryOutline(library, "most"))).toEqual(["base", "  a-two", "  z-one", "    a-two"]);
    expect(lines(libraryOutline(library, "fewest")).slice(1, 3)).toEqual(["  z-one", "    a-two"]);
  });

  it("keeps only matching templates, each with its path from its base", () => {
    const outline = filteredOutline(libraryOutline([...CHAIN, template("other")], "name"), "metawork");

    expect(lines(outline)).toEqual(["ctxm [path]", "  agents-base [path]", "    agents-metawork"]);
    expect(filteredOutline(libraryOutline(CHAIN, "name"), "")).toHaveLength(1);
  });
});
