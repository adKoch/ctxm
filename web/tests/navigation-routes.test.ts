// Screen addresses: every route survives its address, whatever its names hold, and an address of no screen names
// none.

import { describe, expect, it } from "vitest";
import { addressOf, type Route, routeAt } from "../src/lib/routes.ts";
import { HOSTILE, HOSTILE_FILE, HOSTILE_PROJECT } from "../stub/contract.ts";

const HARD_NAMES = [
  "two words",
  "a/b/../c",
  "100% sure?#&token=x",
  "grüße 日本 🦀",
  HOSTILE.rlo,
  HOSTILE.zwsp,
  HOSTILE.markup,
  HOSTILE_PROJECT,
];

function everyRoute(name: string): Route[] {
  return [
    { kind: "library" },
    { kind: "compose" },
    { kind: "projects" },
    { kind: "template", name },
    { kind: "preview", name },
    { kind: "new-template" },
    { kind: "edit-template", name },
    { kind: "fragment", path: name },
    { kind: "project", project: name },
    { kind: "local-diff", project: name },
    { kind: "incoming", project: name },
    { kind: "draft", project: name },
    { kind: "conflict", project: name, file: HOSTILE_FILE },
  ];
}

describe("screen addresses", () => {
  it("give back every route, whatever its names hold", () => {
    for (const name of HARD_NAMES) {
      for (const route of everyRoute(name)) {
        expect(routeAt(addressOf(route))).toEqual(route);
      }
    }
  });

  it("keep each name in one segment, without a raw slash, space or markup", () => {
    const address = addressOf({ kind: "conflict", project: "/home/me/a b", file: HOSTILE.markup });

    expect(address).toBe("#/project/%2Fhome%2Fme%2Fa%20b/conflict/%3Cimg%20src%3Dx%20onerror%3D%22alert(1)%22%3E");
  });

  it("read the library from an empty address", () => {
    expect(routeAt("")).toEqual({ kind: "library" });
    expect(routeAt("#/")).toEqual({ kind: "library" });
  });

  it("name no screen for an address the UI never writes", () => {
    for (const address of [
      "#token=abc",
      "#/nothing",
      "#/template",
      "#/template/",
      "#/template/a/b",
      "#/template/a/preview/b",
      "#/template/a/edit/b",
      "#/new-template/a",
      "#/project/a/conflict",
      "#/project/a/local-diff/b",
      "#/fragment/a/b",
      "#/library/x",
      "#/template/%E0%A4%A",
      "#/template/%ED%A0%80",
    ]) {
      expect(routeAt(address), address).toBeNull();
    }
  });
});
