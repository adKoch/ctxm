// The outline component on the stub library (REQ-008 §2a.1–2a.3): the chain and a fork, two parents, folding, opening
// a template by click or as a focusable button, a missing link and a loop, the sort and the filter.

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import type { Label, TemplateSummary } from "../src/lib/api/types.ts";
import LibraryOutline from "../src/lib/outline/LibraryOutline.svelte";
import type { SortOrder } from "../src/lib/sorting/inherited.ts";
import type { ContractStub } from "../stub/contract.ts";
import { button, labelled, linkedStub, press, recordingClient, texts } from "./helpers.ts";

const CHAIN: [string, string[]][] = [
  ["ctxm", []],
  ["agents-base", ["ctxm"]],
  ["agents-metawork", ["agents-base"]],
  ["coding", ["agents-metawork"]],
];

/** game-code links godot and release-planning, and has a child: the owner's diamond (REQ-008 amendment 1). */
const DIAMOND: [string, string[]][] = [
  ["godot", []],
  ["release-planning", []],
  ["game-code", ["godot", "release-planning"]],
  ["child", ["game-code"]],
];

interface Shown {
  root: HTMLElement;
  opened: Label[];
}

let close: (() => void) | undefined;

afterEach(() => {
  close?.();
  close = undefined;
});

async function outlineOf(stub: ContractStub, view: { order?: SortOrder; filter?: string } = {}): Promise<Shown> {
  const { templates } = await recordingClient(stub).api.listTemplates();
  return shown(templates, view.order ?? "name", view.filter ?? "");
}

function shown(templates: TemplateSummary[], order: SortOrder, filter: string): Shown {
  const root = document.createElement("div");
  document.body.append(root);
  const opened: Label[] = [];
  const component = mount(LibraryOutline, {
    target: root,
    props: { templates, order, filter, open: (name: Label) => opened.push(name) },
  });
  flushSync();
  close = () => {
    unmount(component);
    root.remove();
  };
  return { root, opened };
}

/** The chain, and `my-coding` forked from `coding` by a compose that copies it. */
async function chainAndFork(): Promise<ContractStub> {
  const stub = await linkedStub(CHAIN);
  await recordingClient(stub).api.composeTemplate({
    name: "my-coding",
    sources: [{ template: "coding", follow: false }],
  });
  return stub;
}

/** Every line with the names on its way down from its root, its own last. */
function linePaths(root: HTMLElement): { line: HTMLElement; path: string[] }[] {
  return [...root.querySelectorAll<HTMLElement>(".line")].map((line) => {
    const path: string[] = [];
    for (let item = line.closest("li"); item !== null; item = item.parentElement?.closest("li") ?? null) {
      path.unshift(item.querySelector(":scope > .line .shown")?.textContent ?? "");
    }
    return { line, path };
  });
}

/** The path of each line of `name`, in reading order. */
function pathTo(root: HTMLElement, name: string): string[][] {
  return linePaths(root)
    .map(({ path }) => path)
    .filter((path) => path.at(-1) === name);
}

function lineOf(root: HTMLElement, path: string[]): HTMLElement {
  const found = linePaths(root).find((each) => each.path.join("\n") === path.join("\n"));
  if (found === undefined) {
    throw new Error(`no line ${path.join(" > ")}`);
  }
  return found.line;
}

/** The names of the lines right under `path`, in order. */
function under(root: HTMLElement, path: string[]): string[] {
  return pathsUnder(root, path).map((each) => each.at(-1) ?? "");
}

function pathsUnder(root: HTMLElement, path: string[]): string[][] {
  const prefix = path.join("\n");
  return linePaths(root)
    .map((each) => each.path)
    .filter((each) => each.length === path.length + 1 && each.slice(0, -1).join("\n") === prefix);
}

describe("the library outline", () => {
  it("nests the chain under ctxm and the fork under coding with its pill, and under a second parent alike", async () => {
    const { root } = await outlineOf(await chainAndFork());
    const chain = ["ctxm", "agents-base", "agents-metawork", "coding"];
    expect(pathTo(root, "coding")).toEqual([chain]);
    expect(texts(lineOf(root, [...chain, "my-coding"]), ".badge")).toEqual(["forked"]);
    // A copy also copies the links of its source: so it is under agents-metawork too, as a plain line.
    const copies = ["ctxm/agents-base/agents-metawork/coding/my-coding", "ctxm/agents-base/agents-metawork/my-coding"];
    expect(pathTo(root, "my-coding").map((path) => path.join("/"))).toEqual(copies);
    expect(root.textContent).not.toMatch(/also (under|at the top)/);
  });

  it("repeats a branch under each parent of a diamond, and folds each place on its own", async () => {
    const { root } = await outlineOf(await linkedStub(DIAMOND));
    const places = ["godot/game-code/child", "release-planning/game-code/child"];
    expect(pathTo(root, "child").map((path) => path.join("/"))).toEqual(places);
    const toggles = [...root.querySelectorAll<HTMLButtonElement>('[aria-label="templates under game-code"]')];
    const lists = toggles.map((toggle) => toggle.getAttribute("aria-controls") ?? "");
    expect(new Set(lists).size).toBe(2);
    expect(lists.map((id) => document.getElementById(id)?.tagName)).toEqual(["UL", "UL"]);

    toggles[0]?.click();
    flushSync();
    expect(toggles.map((toggle) => toggle.getAttribute("aria-expanded"))).toEqual(["false", "true"]);
    expect(pathTo(root, "child").map((path) => path.join("/"))).toEqual(places.slice(1));
  });

  it("starts unfolded, folds coding to hide what is under it, and unfolds it again", async () => {
    const { root } = await outlineOf(await chainAndFork());
    const toggle = labelled(root, "templates under coding");
    expect(toggle.getAttribute("aria-expanded")).toBe("true");

    toggle.click();
    flushSync();
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(pathTo(root, "my-coding")).toHaveLength(1);

    toggle.click();
    flushSync();
    expect(pathTo(root, "my-coding")).toHaveLength(2);
  });

  it("opens a template by a click on its name, a native button that Tab reaches and Enter is left to", async () => {
    const outline = await outlineOf(await linkedStub(CHAIN));
    const name = button(outline.root, "agents-base");
    expect([name.type, name.tabIndex]).toEqual(["button", 0]);
    // Underlined only on hover or focus (amendment 1): the link look's class that drops the underline otherwise.
    expect(name.matches(".btn-link.underline-hover")).toBe(true);
    name.focus();
    expect(await press("Enter")).toBe(false);

    name.click();
    expect(outline.opened.map((each) => each.raw)).toEqual(["agents-base"]);
  });

  it("shows a missing link as not in the library and a loop once with its problem", async () => {
    const stub = await linkedStub([
      ["doomed", []],
      ["orphan", ["doomed"]],
      ["loop-a", []],
      ["loop-b", ["loop-a"]],
    ]);
    stub.library.deleteOnDisk("doomed");
    const { root } = await outlineOf(await linkLoop(stub));

    expect(lineOf(root, ["doomed"]).textContent).toContain("not in the library");
    expect(lineOf(root, ["doomed"]).querySelector(".btn")).toBeNull();
    expect(texts(lineOf(root, ["doomed", "orphan"]), ".badge")).toEqual(["problem"]);
    expect([pathTo(root, "loop-a"), pathTo(root, "loop-b")]).toEqual([[["loop-a"]], [["loop-a", "loop-b"]]]);
    expect(lineOf(root, ["loop-a"]).querySelector(".problem")?.textContent).toContain("cycle");
  });

  it("orders children by the sort choice and keeps only matching templates with their paths", async () => {
    const stub = await linkedStub([...CHAIN, ["agents-extra", ["agents-base", "ctxm"]]]);
    const byName = await outlineOf(stub);
    expect(under(byName.root, ["ctxm"])).toEqual(["agents-base", "agents-extra"]);
    close?.();
    const most = await outlineOf(stub, { order: "most" });
    expect(under(most.root, ["ctxm"])).toEqual(["agents-extra", "agents-base"]);
    close?.();

    const { root } = await outlineOf(stub, { filter: "metawork" });
    expect(texts(root, ".line > .btn .shown")).toEqual(["ctxm", "agents-base", "agents-metawork"]);
  });
});

/** Saves `loop-a` linking `loop-b`, which links it back. */
async function linkLoop(stub: ContractStub): Promise<ContractStub> {
  const { api } = recordingClient(stub);
  const { commit: readAt } = await api.listTemplates();
  await api.saveTemplate({ name: "loop-a", readAt, variables: [], entries: [{ kind: "link", template: "loop-b" }] });
  return stub;
}
