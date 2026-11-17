// The Library's four views (REQ-008 §2.2, §2a.2): the switch beside the filter offers List, Outline, Graph and Network
// with List chosen, the sort shows with List and Outline only, and the filter and sort stay across the switches.

import { afterEach, describe, expect, it, vi } from "vitest";
import { button, click, linkedStub, type Mounted, mountApp, settle, texts } from "./helpers.ts";

const CHAIN: [string, string[]][] = [
  ["agents-base", []],
  ["agents-metawork", ["agents-base"]],
  ["coding", ["agents-metawork"]],
];

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
  vi.restoreAllMocks();
});

async function library(): Promise<Mounted> {
  // The network's opening animation is not what these tests watch: with less motion it settles at once.
  vi.spyOn(window, "matchMedia").mockReturnValue({ matches: true } as MediaQueryList);
  const mounted = mountApp({ stub: await linkedStub(CHAIN) });
  await settle();
  return mounted;
}

function switchWords(mounted: Mounted): string[] {
  return texts(mounted.root, '[role="search"] [aria-label="Show the templates as"] button').map((word) => word.trim());
}

function chosen(mounted: Mounted): string[] {
  return switchWords(mounted).filter((word) => button(mounted.root, word).getAttribute("aria-pressed") === "true");
}

function sortField(mounted: Mounted): HTMLSelectElement | null {
  return mounted.root.querySelector<HTMLSelectElement>("label.sort select");
}

function filterField(mounted: Mounted): HTMLInputElement {
  const field = mounted.root.querySelector<HTMLInputElement>('[role="search"] input');
  if (field === null) {
    throw new Error("no filter box");
  }
  return field;
}

async function filterBy(mounted: Mounted, text: string): Promise<void> {
  const field = filterField(mounted);
  field.value = text;
  field.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

async function sortBy(mounted: Mounted, order: string): Promise<void> {
  const field = sortField(mounted);
  if (field === null) {
    throw new Error("no sort choice");
  }
  field.value = order;
  field.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

/** The names on the outline's lines that match the filter, in reading order. */
function outlineMatches(mounted: Mounted): string[] {
  return texts(mounted.root, '[aria-label="library outline"] li:not(.path-only) > .line button .shown');
}

function dimmedIn(mounted: Mounted, area: string): string[] {
  return texts(mounted.root, `${area} .dimmed .name`);
}

describe("the Library's four views", () => {
  it("offers List, Outline, Graph and Network beside the filter, List chosen, and sorts only List and Outline", async () => {
    app = await library();
    expect(switchWords(app)).toEqual(["List", "Outline", "Graph", "Network"]);
    expect(chosen(app)).toEqual(["List"]);

    const sortShown: Record<string, boolean> = {};
    for (const word of ["Outline", "Graph", "Network", "List"]) {
      await click(app.root, word);
      expect(chosen(app)).toEqual([word]);
      sortShown[word] = sortField(app) !== null;
    }
    expect(sortShown).toEqual({ Outline: true, Graph: false, Network: false, List: true });
  });

  it("shows each view's own picture of the library", async () => {
    app = await library();
    await click(app.root, "Outline");
    expect(texts(app.root, '[aria-label="library outline"] .line button .shown')).toContain("coding");
    expect(app.root.querySelector(".templates")).toBeNull();

    await click(app.root, "Graph");
    expect(texts(app.root, ".graph .name")).toContain("coding");

    await click(app.root, "Network");
    expect(texts(app.root, ".network .name")).toContain("coding");
    expect(app.root.querySelector(".graph")).toBeNull();
  });

  it("keeps the filter and the sort across every view, each view showing them its way", async () => {
    app = await library();
    await sortBy(app, "most");
    await filterBy(app, "agents");
    expect(texts(app.root, ".templates .card-header .shown")).toEqual(["agents-metawork", "agents-base"]);

    await click(app.root, "Outline");
    expect(sortField(app)?.value).toBe("most");
    expect(outlineMatches(app)).toEqual(["agents-base", "agents-metawork"]);

    await click(app.root, "Graph");
    expect(filterField(app).value).toBe("agents");
    expect(dimmedIn(app, ".graph")).toContain("coding");
    expect(dimmedIn(app, ".graph")).not.toContain("agents-base");

    await click(app.root, "Network");
    expect(dimmedIn(app, ".network")).toContain("coding");
    expect(dimmedIn(app, ".network")).not.toContain("agents-metawork");

    await click(app.root, "List");
    expect(sortField(app)?.value).toBe("most");
    expect(texts(app.root, ".templates .card-header .shown")).toEqual(["agents-metawork", "agents-base"]);
  });
});
