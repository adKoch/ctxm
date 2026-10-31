// Every screen at its own address: the browser's back and forward, reload, and an address that never holds the
// token (REQ-002 §2.1, §3).

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { GAME, label } from "../stub/contract.ts";
import { click, heading, type Mounted, mountApp, reloadApp, settle, TOKEN } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

async function open(...buttons: string[]): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  for (const text of buttons) {
    await click(mounted.root, text);
  }
  return mounted;
}

async function browser(step: "back" | "forward"): Promise<void> {
  window.history[step]();
  await settle();
}

/** The same tab loaded again; `forgetEntry` as when the address is typed or opened from a bookmark. */
async function reload(mounted: Mounted, forgetEntry = false): Promise<Mounted> {
  mounted.close();
  if (forgetEntry) {
    window.history.replaceState(null, "", window.location.hash);
  }
  const again = reloadApp({ stub: mounted.stub });
  await settle();
  return again;
}

const CONFLICT = ["Projects", GAME, `resolve ${label("CLAUDE.md").shown}`];

const SCREENS: Record<string, string[]> = {
  template: ["rust"],
  project: ["Projects", GAME],
  "local diff": ["Projects", GAME, "Local diff"],
  "incoming changes": ["Projects", GAME, "Incoming changes"],
  conflict: CONFLICT,
};

describe("browser history", () => {
  it("moves back and forward between screens", async () => {
    app = await open("Projects", GAME, "Local diff");
    expect(heading(app)).toBe(`Local diff of ${GAME}`);

    await browser("back");
    expect(heading(app)).toBe(`Project ${GAME}`);
    await browser("back");
    expect(heading(app)).toBe("Projects");
    await browser("forward");
    expect(heading(app)).toBe(`Project ${GAME}`);
  });

  it("has no Back button of its own: the browser's back returns to the screen before", async () => {
    app = await open("Projects", GAME);
    const buttons = [...app.root.querySelectorAll("button")].map((found) => found.textContent?.trim());
    expect(buttons).not.toContain("Back");

    await browser("back");
    expect(heading(app)).toBe("Projects");
    expect(window.location.hash).toBe("#/projects");
  });

  it("adds no entry when the screen shown is opened again", async () => {
    app = await open("Projects");
    const entries = window.history.length;
    await click(app.root, "Projects");

    expect(window.history.length).toBe(entries);
    expect(heading(app)).toBe("Projects");
  });
});

describe("reload", () => {
  for (const [screen, buttons] of Object.entries(SCREENS)) {
    it(`shows the same ${screen} again, from its history entry or its address alone`, async () => {
      app = await open(...buttons);
      const [address, shown] = [window.location.hash, heading(app)];

      app = await reload(app);
      expect([window.location.hash, heading(app)]).toEqual([address, shown]);
      app = await reload(app, true);
      expect([window.location.hash, heading(app)]).toEqual([address, shown]);
    });
  }

  it("keeps only the screen in an entry, and reads an entry of the version that also kept a depth", async () => {
    app = await open("Projects", GAME, "Local diff");
    const entry = window.history.state as object;
    expect(Object.keys(entry)).toEqual(["screen"]);

    app = await reload(app);
    const fromEntry = app.calls.map((call) => call.url);
    window.history.replaceState({ ...entry, depth: 3 }, "", window.location.hash);
    app = await reload(app);
    expect(heading(app)).toBe(`Local diff of ${GAME}`);
    expect(app.calls.map((call) => call.url)).toEqual(fromEntry);
  });

  it("does not repeat a resolution's note", async () => {
    app = await open(...CONFLICT);
    const editor = app.root.querySelector<HTMLElement>(".cm-merge-a");
    const view = editor === null ? null : EditorView.findFromDOM(editor);
    view?.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: "# Rules\nUse tabs.\n" } });
    await click(app.root, "Review the resolution");
    await click(app.root, "Confirm and resolve");
    expect(app.root.querySelector(".done")?.textContent).toContain("Resolved");

    app = await reload(app);
    expect(heading(app)).toBe(`Project ${GAME}`);
    expect(app.root.querySelector(".done")).toBeNull();
  });
});

describe("the token", () => {
  it("is in no address and no history entry", async () => {
    app = await open("Projects", GAME, "Incoming changes");
    const seen = [window.location.href, JSON.stringify(window.history.state)];
    for (const step of ["back", "back", "forward"] as const) {
      await browser(step);
      seen.push(window.location.href, JSON.stringify(window.history.state));
    }

    expect(seen.filter((text) => text.includes(TOKEN))).toEqual([]);
  });
});
