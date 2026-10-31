// The filter of Library and Projects (REQ-002 §2.3) against the contract stub: the list narrows as the user types,
// says when nothing matches and how to clear it, and matches names as they are shown, hostile ones included.

import { afterEach, describe, expect, it } from "vitest";
import { HOSTILE, HOSTILE_PROJECT, label } from "../stub/contract.ts";
import { button, click, type Mounted, mountApp, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function filterField(mounted: Mounted): HTMLInputElement {
  const field = mounted.root.querySelector<HTMLInputElement>('[role="search"] input');
  if (field === null) {
    throw new Error("no filter box");
  }
  return field;
}

/** Types `text` into the filter box as the user would: its whole value, then an input event. */
async function type(mounted: Mounted, text: string): Promise<void> {
  const field = filterField(mounted);
  field.value = text;
  field.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

function templateNames(mounted: Mounted): string[] {
  return texts(mounted.root, ".templates .card-header .shown");
}

function projectPaths(mounted: Mounted): string[] {
  return texts(mounted.root, ".projects li .card-header .shown");
}

async function library(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  return mounted;
}

describe("filtering the templates", () => {
  it("narrows the list as the user types and shows all again once cleared", async () => {
    app = await library();
    const all = templateNames(app);

    await type(app, "r");
    expect(templateNames(app)).toEqual(all.filter((name) => name.toLowerCase().includes("r")));
    await type(app, "rus");
    expect(templateNames(app)).toEqual(["rust"]);
    await type(app, "");
    expect(templateNames(app)).toEqual(all);
  });

  it("ignores case", async () => {
    app = await library();
    await type(app, "RUST");

    expect(templateNames(app)).toEqual(["rust"]);
  });

  it("says nothing matches, and its button clears the filter and focuses the box", async () => {
    app = await library();
    const all = templateNames(app);
    await type(app, "no such name");

    expect(templateNames(app)).toEqual([]);
    expect(app.root.querySelector('[role="status"]')?.textContent).toMatch(/No template matches\s+no such name\./);
    expect(app.root.textContent).toContain("Clear the filter");
    button(app.root, "Clear the filter").click();
    await settle();

    expect(templateNames(app)).toEqual(all);
    expect(document.activeElement).toBe(filterField(app));
  });

  it("clears the filter on Esc in the box", async () => {
    app = await library();
    const all = templateNames(app);
    await type(app, "rus");
    filterField(app).dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await settle();

    expect(templateNames(app)).toEqual(all);
  });
});

describe("filtering hostile names", () => {
  it("matches the escaped form a name is shown in, never the raw characters", async () => {
    app = await library();
    await type(app, "u{202e}exe");
    expect(templateNames(app)).toEqual([label(HOSTILE.rlo).shown]);

    await type(app, HOSTILE.rlo);
    expect(templateNames(app)).toEqual([]);
    expect(app.root.textContent).not.toContain(HOSTILE.rlo);
    expect(app.root.querySelector("code.typed")?.textContent).toBe("invoice\\u{202e}exe.md");
  });

  it("keeps markup in a matching name as text", async () => {
    app = await library();
    await type(app, "onerror");

    expect(templateNames(app)).toEqual([label(HOSTILE.markup).shown]);
    expect(app.root.querySelector("script, [onerror]")).toBeNull();
  });

  it("finds a project by the escaped ZWSP, NBSP and RLO of its path", async () => {
    app = await library();
    await click(app.root, "Projects");
    await type(app, "width\\u{a0}pro");

    expect(projectPaths(app)).toEqual([label(HOSTILE_PROJECT).shown]);
    expect(app.root.textContent).not.toContain(HOSTILE_PROJECT);
  });
});

describe("filtering the projects", () => {
  it("narrows the projects by path and says when none matches", async () => {
    app = await library();
    await click(app.root, "Projects");
    await type(app, "GAME");
    expect(projectPaths(app)).toEqual(["/home/me/game"]);

    await type(app, "nowhere");
    expect(projectPaths(app)).toEqual([]);
    expect(app.root.querySelector('[role="status"]')?.textContent).toMatch(/No project matches\s+nowhere\./);
  });
});
