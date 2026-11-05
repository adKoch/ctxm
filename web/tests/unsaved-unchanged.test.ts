// Leaving a screen whose changes were never made or are stored already (REQ-004 §2.4): nothing asks. Against the
// contract stub.

import { afterEach, describe, expect, it } from "vitest";
import { click, goBack, heading, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function question(mounted: Mounted): HTMLDialogElement | null {
  return mounted.root.querySelector<HTMLDialogElement>("dialog.leave-question");
}

async function typeName(mounted: Mounted, name: string): Promise<void> {
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]');
  if (input === null) {
    throw new Error("no name field");
  }
  input.value = name;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

/** The Library, opened in a new tab. */
async function library(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  return mounted;
}

describe("leaving without changes", () => {
  it("asks nothing when nothing was typed or the edit was cancelled", async () => {
    app = await library();
    await click(app.root, "rust");
    await click(app.root, "Edit");
    await click(app.root, "Cancel");
    await click(app.root, "Compose a template");
    await click(app.root, "Library");

    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("Library");
    await goBack();
    expect(heading(app)).toContain("Compose a template");
  });

  it("asks nothing when the editor opened on a template is left unchanged", async () => {
    app = await library();
    await click(app.root, "rust");
    await click(app.root, "Edit template");
    await click(app.root, "Library");

    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("Library");
  });

  it("asks nothing after the template is saved, and Back skips the editor", async () => {
    app = await library();
    await click(app.root, "New template");
    await typeName(app, "draft");
    await click(app.root, "Save");
    expect(heading(app)).toContain("draft");

    await goBack();
    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("Library");
  });

  it("asks nothing when Compose is left after its template is stored", async () => {
    app = await library();
    await click(app.root, "Compose a template");
    await typeName(app, "game-art");
    await click(app.root, "add rust");
    await click(app.root, "Review");
    await click(app.root, "Store the template");
    expect(app.root.textContent).toMatch(/Stored template\s+game-art/);

    await click(app.root, "Library");
    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("Library");
  });
});
