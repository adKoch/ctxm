// The frame every screen sits in: the sidebar shows where you are, the breadcrumb the way there, and every part of
// both is a link that opens its screen (REQ-002 §2.1).

import { afterEach, describe, expect, it } from "vitest";
import { GAME, label, SEVERAL } from "../stub/contract.ts";
import { click, heading, type Mounted, openAddress, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

const CONFLICT = `#/project/${encodeURIComponent(GAME)}/conflict/CLAUDE.md`;
const DRAFT = `#/project/${encodeURIComponent(SEVERAL)}/draft`;

function sidebar(mounted: Mounted): HTMLAnchorElement[] {
  return [...mounted.root.querySelectorAll<HTMLAnchorElement>('nav[aria-label="Sections"] a')];
}

function crumbs(mounted: Mounted): HTMLElement[] {
  return [...mounted.root.querySelectorAll<HTMLElement>('nav[aria-label="Breadcrumb"] li > *')];
}

function highlighted(mounted: Mounted): string[] {
  return sidebar(mounted)
    .filter((link) => link.getAttribute("aria-current") === "page")
    .map((link) => link.textContent ?? "");
}

describe("the sidebar", () => {
  const sections: [string, string][] = [
    ["#/library", "Library"],
    ["#/template/rust", "Library"],
    ["#/template/rust/preview", "Library"],
    ["#/template/rust/edit", "Library"],
    ["#/new-template", "Library"],
    ["#/compose", "Compose"],
    ["#/projects", "Projects"],
    [`#/project/${encodeURIComponent(GAME)}`, "Projects"],
    [`#/project/${encodeURIComponent(GAME)}/local-diff`, "Projects"],
    [`#/project/${encodeURIComponent(GAME)}/incoming`, "Projects"],
    [DRAFT, "Projects"],
    [CONFLICT, "Projects"],
    ["#/template/gone", "Library"],
  ];

  for (const [address, section] of sections) {
    it(`holds Library, Projects and Compose and highlights ${section} at ${address}`, async () => {
      app = await openAddress(address);

      expect(sidebar(app).map((link) => link.textContent)).toEqual(["Library", "Projects", "Compose"]);
      expect(highlighted(app)).toEqual([section]);
    });
  }

  it("highlights nothing at an address that names no screen", async () => {
    app = await openAddress("#/nothing/here");

    expect(highlighted(app)).toEqual([]);
  });

  it("links each section to its address and opens it in place", async () => {
    app = await openAddress("#/library");
    expect(sidebar(app).map((link) => link.getAttribute("href"))).toEqual(["#/library", "#/projects", "#/compose"]);

    await click(app.root, "Compose");

    expect(window.location.hash).toBe("#/compose");
    expect(highlighted(app)).toEqual(["Compose"]);
  });
});

describe("the breadcrumb", () => {
  it("reads Projects › game › CLAUDE.md on the conflict screen", async () => {
    app = await openAddress(CONFLICT);

    expect(crumbs(app).map((crumb) => crumb.textContent?.trim())).toEqual([
      "Projects",
      "game",
      label("CLAUDE.md").shown,
    ]);
    expect(crumbs(app).at(-1)?.getAttribute("aria-current")).toBe("page");
    expect(crumbs(app)[1]?.getAttribute("title")).toBe(GAME);
  });

  it("reads Projects › shooter › Draft on the draft screen", async () => {
    app = await openAddress(DRAFT);

    expect(crumbs(app).map((crumb) => crumb.textContent?.trim())).toEqual(["Projects", "shooter", "Draft"]);
    expect(crumbs(app).at(-1)?.getAttribute("aria-current")).toBe("page");
  });

  it("opens the project from its part", async () => {
    app = await openAddress(CONFLICT);
    await click(app.root, "game");

    expect(heading(app)).toBe(`Project ${GAME}`);
    expect(window.location.hash).toBe(`#/project/${encodeURIComponent(GAME)}`);
  });

  it("keeps a history entry a browser can store (happy-dom does not clone it)", async () => {
    app = await openAddress(CONFLICT);
    await click(app.root, "game");

    expect(() => structuredClone(window.history.state)).not.toThrow();
  });

  it("opens Projects from its first part", async () => {
    app = await openAddress(CONFLICT);
    crumbs(app)[0]?.click();
    await settle();

    expect(heading(app)).toBe("Projects");
  });

  it("makes every part a link, so the keyboard reaches each one", async () => {
    app = await openAddress(`#/project/${encodeURIComponent(GAME)}/local-diff`);

    expect(crumbs(app).map((crumb) => crumb.tagName)).toEqual(["A", "A", "A"]);
    expect(crumbs(app).map((crumb) => crumb.getAttribute("href"))).toEqual([
      "#/projects",
      `#/project/${encodeURIComponent(GAME)}`,
      `#/project/${encodeURIComponent(GAME)}/local-diff`,
    ]);
  });

  it("shows the template on the way to its preview", async () => {
    app = await openAddress("#/template/rust/preview");

    expect(crumbs(app).map((crumb) => crumb.textContent?.trim())).toEqual(["Library", "rust", "Preview"]);
  });

  it("shows the template on the way to its editor, and the Library on the way to a new one", async () => {
    app = await openAddress("#/template/rust/edit");
    expect(crumbs(app).map((crumb) => crumb.textContent?.trim())).toEqual(["Library", "rust", "Edit"]);
    app.close();

    app = await openAddress("#/new-template");
    expect(crumbs(app).map((crumb) => crumb.textContent?.trim())).toEqual(["Library", "New template"]);
  });

  it("says Not found under the section of what is missing", async () => {
    app = await openAddress("#/template/gone");

    expect(crumbs(app).map((crumb) => crumb.textContent?.trim())).toEqual(["Library", "Not found"]);
  });
});
