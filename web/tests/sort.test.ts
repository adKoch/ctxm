// The sort of a template list (REQ-007 §2.3, §2a.2): the count is every template the lineage lists, once; an
// unreadable template counts 0 after the others with 0; ties and the name sort follow the server's code point order.

import { describe, expect, it } from "vitest";
import type { Ancestor, TemplateSummary } from "../src/lib/api/types.ts";
import { compareNames, inheritedCount, type SortOrder, sortedTemplates } from "../src/lib/sorting/inherited.ts";

function label(text: string) {
  return { raw: text, shown: text };
}

function direct(name: string): Ancestor {
  return { kind: "direct", template: label(name), inLibrary: true };
}

function indirect(name: string, via: string): Ancestor {
  return { kind: "indirect", template: label(name), via: label(via), inLibrary: true };
}

function forked(name: string): Ancestor {
  return { kind: "forked", template: label(name), commit: label("3f2c1a9"), inLibrary: true };
}

function summary(name: string, ancestors: Ancestor[] | null): TemplateSummary {
  const lineage = ancestors === null ? null : { ancestors, problem: null };
  return { name: label(name), description: null, madeByCopy: false, problem: null, lineage };
}

const LIBRARY = [
  summary("coding", [direct("agents-metawork"), indirect("agents-base", "agents-metawork")]),
  summary("broken", null),
  summary("agents-metawork", [direct("agents-base")]),
  summary("zeta", []),
  summary("agents-base", []),
];

function names(order: SortOrder): string[] {
  return sortedTemplates(LIBRARY, order).map((template) => template.name.raw);
}

describe("how much a template inherits", () => {
  it("counts direct links, forked sources and indirect links", () => {
    const joined = summary("joined", [direct("c"), forked("a"), forked("b"), indirect("d", "c")]);

    expect(inheritedCount(joined)).toBe(4);
  });

  it("counts a template listed both as linked and as forked once", () => {
    expect(inheritedCount(summary("both", [direct("a"), forked("a")]))).toBe(1);
  });

  it("counts an unreadable template as 0", () => {
    expect(inheritedCount(summary("broken", null))).toBe(0);
  });
});

describe("sorting templates", () => {
  it("sorts by name A–Z", () => {
    expect(names("name")).toEqual(["agents-base", "agents-metawork", "broken", "coding", "zeta"]);
  });

  it("puts the fewest inherited first, ties by name, an unreadable one after the other zeros", () => {
    expect(names("fewest")).toEqual(["agents-base", "zeta", "broken", "agents-metawork", "coding"]);
  });

  it("puts the most inherited first, ties by name, an unreadable one last", () => {
    expect(names("most")).toEqual(["coding", "agents-metawork", "agents-base", "zeta", "broken"]);
  });

  it("leaves the list it was given as it was", () => {
    sortedTemplates(LIBRARY, "fewest");

    expect(LIBRARY.map((template) => template.name.raw)[0]).toBe("coding");
  });

  it("compares names by code point, as the server sorts them", () => {
    expect(compareNames("\u{ff5e}", "\u{1f600}")).toBeLessThan(0);
    expect(compareNames("a", "ab")).toBeLessThan(0);
    expect(compareNames("B", "a")).toBeLessThan(0);
  });
});
