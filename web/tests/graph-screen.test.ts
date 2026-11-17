// The Library's graph (REQ-007 §2.4, §2a.4–2a.6): switched on beside the filter, a box per template that opens its
// page, a labelled dashed line for a fork, missing templates and loops shown, the filter dimming, and back to the list.

import { afterEach, describe, expect, it } from "vitest";
import { ContractStub } from "../stub/contract.ts";
import {
  button,
  click,
  heading,
  linkedStub,
  type Mounted,
  mountApp,
  press,
  recordingClient,
  settle,
  texts,
} from "./helpers.ts";

const CHAIN: [string, string[]][] = [
  ["agents-base", []],
  ["agents-metawork", ["agents-base"]],
  ["coding", ["agents-metawork"]],
];

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** The chain, and `my-coding` forked from `coding`. */
async function chainAndFork(): Promise<ContractStub> {
  const stub = await linkedStub(CHAIN);
  await recordingClient(stub).api.composeTemplate({
    name: "my-coding",
    sources: [{ template: "coding", follow: false }],
  });
  return stub;
}

async function graphOf(stub: ContractStub): Promise<Mounted> {
  const mounted = mountApp({ stub });
  await settle();
  await click(mounted.root, "Graph");
  return mounted;
}

function node(mounted: Mounted, name: string): Element {
  const found = [...mounted.root.querySelectorAll(".graph foreignObject")].find(
    (each) => each.querySelector(".name")?.textContent === name,
  );
  if (found === undefined) {
    throw new Error(`no node ${name}`);
  }
  return found;
}

function badgesOf(mounted: Mounted, name: string): string[] {
  return [...node(mounted, name).querySelectorAll(".badge")].map((badge) => badge.textContent ?? "");
}

function forkLabels(mounted: Mounted): string[] {
  return texts(mounted.root, ".edge-fork .fork-label");
}

function rowOf(mounted: Mounted, name: string): number {
  return Number(node(mounted, name).getAttribute("y"));
}

describe("the Library's graph", () => {
  it("draws each template once, an arrow per link and a labelled dashed line per fork, bases on top", async () => {
    app = await graphOf(new ContractStub());
    const before = { links: app.root.querySelectorAll(".edge-link").length, forks: forkLabels(app).length };
    app.close();
    app = await graphOf(await chainAndFork());
    const names = texts(app.root, ".graph .name");

    expect(names.filter((name) => name === "coding")).toHaveLength(1);
    expect(new Set(names).size).toBe(names.length);
    // The chain's two, and the link to agents-metawork that my-coding copied from coding.
    expect(app.root.querySelectorAll(".edge-link")).toHaveLength(before.links + 3);
    expect(forkLabels(app)).toEqual([...Array(before.forks + 1)].map(() => "forked"));
    expect(rowOf(app, "agents-base")).toBe(rowOf(app, "markdown"));
    expect(rowOf(app, "agents-base")).toBeLessThan(rowOf(app, "agents-metawork"));
    expect(rowOf(app, "agents-metawork")).toBeLessThan(rowOf(app, "coding"));
    expect(rowOf(app, "coding")).toBeLessThan(rowOf(app, "my-coding"));
    expect(app.root.querySelector('[aria-label="legend"]')?.textContent).toContain("forked from");
  });

  it("opens a template's page on a click", async () => {
    app = await graphOf(await chainAndFork());
    node(app, "coding").querySelector("button")?.click();
    await settle();

    expect(heading(app)).toBe("Template coding");
  });

  // happy-dom does not turn Enter on a button into a click (Chrome does, checked by hand): what makes Enter work is a
  // native, focusable button that no shortcut takes the key from.
  it("lets Tab reach each box as a button, in reading order, and leaves Enter to it", async () => {
    app = await graphOf(await chainAndFork());
    const boxes = [...app.root.querySelectorAll<HTMLButtonElement>(".graph button.node")];
    expect(boxes.map((box) => box.type)).not.toContain("submit");
    expect(boxes.map((box) => box.tabIndex).every((index) => index === 0)).toBe(true);
    expect(texts(app.root, ".graph button.node .name").indexOf("agents-base")).toBeLessThan(
      texts(app.root, ".graph button.node .name").indexOf("coding"),
    );

    const box = boxes[0];
    box?.focus();
    expect(document.activeElement).toBe(box);
    expect(await press("Enter")).toBe(false);
  });

  it("shows a missing template as not in the library, marks a loop, and dims what the filter leaves out", async () => {
    const stub = await linkedStub([
      ...CHAIN,
      ["doomed", []],
      ["orphan", ["doomed"]],
      ["loop-a", []],
      ["loop-b", ["loop-a"]],
    ]);
    stub.library.deleteOnDisk("doomed");
    app = await graphOf(await linkLoop(stub));

    expect(node(app, "doomed").textContent).toContain("not in the library");
    expect(node(app, "doomed").querySelector("button")).toBeNull();
    expect(badgesOf(app, "loop-a")).toEqual(["problem"]);
    expect(badgesOf(app, "orphan")).toEqual(["problem"]);
    expect(badgesOf(app, "agents-base")).toEqual([]);

    const field = app.root.querySelector<HTMLInputElement>('[role="search"] input');
    if (field === null) {
      throw new Error("no filter box");
    }
    field.value = "agents";
    field.dispatchEvent(new Event("input", { bubbles: true }));
    await settle();
    expect(node(app, "coding").classList.contains("dimmed")).toBe(true);
    expect(node(app, "agents-metawork").classList.contains("dimmed")).toBe(false);
  });

  it("goes back to the list as it was, sort beside the filter again", async () => {
    app = await graphOf(await chainAndFork());
    expect(app.root.querySelector("label.sort")).toBeNull();
    expect(button(app.root, "Graph").getAttribute("aria-pressed")).toBe("true");

    await click(app.root, "List");
    expect(app.root.querySelector(".graph")).toBeNull();
    expect(app.root.querySelector("label.sort")).not.toBeNull();
    expect(texts(app.root, ".templates .card-header .shown")).toContain("my-coding");
  });
});

/** Saves `loop-a` linking `loop-b`, which links it back. */
async function linkLoop(stub: ContractStub): Promise<ContractStub> {
  const { api } = recordingClient(stub);
  const { commit: readAt } = await api.listTemplates();
  const entries = [{ kind: "link" as const, template: "loop-b" }];
  await api.saveTemplate({ name: "loop-a", readAt, variables: [], entries });
  return stub;
}
