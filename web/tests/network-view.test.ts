// The library network component (REQ-008 §2.3–2.4, §2a.4–2a.6) against the stub: each template once with the
// layered graph's marks and a legend, the same picture on every mount, opening by click and keyboard, dragging,
// problems, the filter, and the settled picture at once when less motion is asked for.

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Label, TemplateSummary } from "../src/lib/api/types.ts";
import LibraryNetwork from "../src/lib/network/LibraryNetwork.svelte";
import { linkedStub, recordingClient, settle, texts } from "./helpers.ts";

/** A chain, a diamond, a template linking a deleted one, and `my-coding` forked from `coding`. */
async function library(): Promise<TemplateSummary[]> {
  const stub = await linkedStub([
    ["agents-base", []],
    ["agents-metawork", ["agents-base"]],
    ["coding", ["agents-metawork"]],
    ["left", ["agents-base"]],
    ["right", ["agents-base"]],
    ["join", ["left", "right"]],
    ["doomed", []],
    ["orphan", ["doomed"]],
  ]);
  stub.library.deleteOnDisk("doomed");
  const { api } = recordingClient(stub);
  await api.composeTemplate({ name: "my-coding", sources: [{ template: "coding", follow: false }] });
  return (await api.listTemplates()).templates;
}

interface Shown {
  root: HTMLElement;
  opened: string[];
  close: () => void;
}

function shown(templates: readonly TemplateSummary[], filter = ""): Shown {
  const root = document.createElement("div");
  document.body.append(root);
  const opened: string[] = [];
  const open = (name: Label) => opened.push(name.raw);
  const component = mount(LibraryNetwork, { target: root, props: { templates, filter, open } });
  flushSync();
  const close = () => {
    unmount(component);
    root.remove();
  };
  return { root, opened, close };
}

function reduceMotion(reduce: boolean): void {
  vi.spyOn(window, "matchMedia").mockReturnValue({ matches: reduce } as MediaQueryList);
}

function box(view: Shown, name: string): Element {
  const found = [...view.root.querySelectorAll(".network foreignObject")].find(
    (each) => each.querySelector(".name")?.textContent === name,
  );
  if (found === undefined) {
    throw new Error(`no box ${name}`);
  }
  return found;
}

function placeOf(view: Shown, name: string): string {
  return `${box(view, name).getAttribute("x")},${box(view, name).getAttribute("y")}`;
}

function places(view: Shown): string[] {
  return texts(view.root, ".network .name").map((name) => `${name}@${placeOf(view, name)}`);
}

let views: Shown[] = [];

function track(view: Shown): Shown {
  views.push(view);
  return view;
}

afterEach(() => {
  for (const view of views) {
    view.close();
  }
  views = [];
  vi.restoreAllMocks();
});

describe("the library network", () => {
  it("draws each template once, solid links, dashed labelled forks, and a legend in words", async () => {
    reduceMotion(true);
    const plain = (await recordingClient().api.listTemplates()).templates;
    const before = track(shown(plain));
    const baseline = { links: before.root.querySelectorAll(".edge-link").length, forks: forkCount(before) };
    const view = track(shown(await library()));
    const names = texts(view.root, ".network .name");

    expect(new Set(names).size).toBe(names.length);
    expect(names).toContain("coding");
    // agents-metawork, coding, left, right, join (2), orphan; my-coding's copied link to agents-metawork.
    expect(view.root.querySelectorAll(".edge-link").length).toBe(baseline.links + 8);
    expect(forkCount(view)).toBe(baseline.forks + 1);
    expect(texts(view.root, ".edge-fork .fork-label")).toContain("forked");
    const legend = view.root.querySelector('[aria-label="legend"]')?.textContent ?? "";
    expect(legend).toContain("links");
    expect(legend).toContain('forked from (dashed, labelled "forked")');
  });

  it("shows the same settled picture on every visit when less motion is asked for", async () => {
    reduceMotion(true);
    const templates = await library();
    const first = places(track(shown(templates)));

    await settle();
    expect(places(track(shown(templates)))).toEqual(first);
  });

  it("opens with an animation that ends on the same picture", async () => {
    const templates = await library();
    reduceMotion(true);
    const settled = places(track(shown(templates)));
    reduceMotion(false);
    const animated = track(shown(templates));

    expect(places(animated)).not.toEqual(settled);
    await vi.waitFor(() => expect(places(animated)).toEqual(settled), { timeout: 3000, interval: 50 });
  });

  it("opens a template on a click, lets Tab reach each box in name order, and a drag does not open", async () => {
    reduceMotion(true);
    const view = track(shown(await library()));
    const boxes = [...view.root.querySelectorAll<HTMLButtonElement>(".network button.node")];
    const order = boxes.map((each) => each.querySelector(".name")?.textContent ?? "");

    expect(boxes.every((each) => each.type === "button" && each.tabIndex === 0)).toBe(true);
    expect(order).toEqual([...order].sort());
    box(view, "coding").querySelector("button")?.click();
    expect(view.opened).toEqual(["coding"]);

    const before = placeOf(view, "join");
    dragBy(box(view, "join").querySelector("button"), { x: 120, y: 80 });
    box(view, "join")
      .querySelector("button")
      ?.dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 1 }));
    expect(view.opened).toEqual(["coding"]);
    expect(placeOf(view, "join")).not.toBe(before);
  });

  it("moves a dragged template's neighbours too, until the next visit", async () => {
    reduceMotion(true);
    const templates = await library();
    const view = track(shown(templates));
    const settled = places(view);
    const left = placeOf(view, "left");

    dragBy(box(view, "join").querySelector("button"), { x: 200, y: 150 });
    expect(placeOf(view, "left")).not.toBe(left);
    expect(places(track(shown(templates)))).toEqual(settled);
  });

  it("marks problems and missing templates, and dims what the filter leaves out", async () => {
    reduceMotion(true);
    const view = track(shown(await library(), "agents"));

    expect(box(view, "doomed").textContent).toContain("not in the library");
    expect(box(view, "doomed").querySelector("button")).toBeNull();
    expect([...box(view, "orphan").querySelectorAll(".badge")].map((badge) => badge.textContent)).toEqual(["problem"]);
    expect(box(view, "coding").classList.contains("dimmed")).toBe(true);
    expect(box(view, "agents-metawork").classList.contains("dimmed")).toBe(false);
  });
});

function forkCount(view: Shown): number {
  return view.root.querySelectorAll(".edge-fork").length;
}

/** Presses `target`, moves the pointer by `by` in steps, and lets go. */
function dragBy(target: Element | null, by: { x: number; y: number }): void {
  const at = (step: number) => ({ clientX: 100 + (by.x * step) / 4, clientY: 100 + (by.y * step) / 4 });
  const send = (type: string, step: number) =>
    target?.dispatchEvent(new PointerEvent(type, { bubbles: true, button: 0, pointerId: 1, ...at(step) }));
  send("pointerdown", 0);
  for (const step of [1, 2, 3, 4]) {
    send("pointermove", step);
  }
  send("pointerup", 4);
  flushSync();
}
