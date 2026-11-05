// The keys while the leave question is shown (REQ-004 §2.4, §4): only the question reacts, the window's shortcuts
// rest behind it, and a shortcut that asked finishes only once the user leaves. Against the contract stub.

import { afterEach, describe, expect, it } from "vitest";
import { click, heading, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function question(mounted: Mounted): HTMLDialogElement | null {
  return mounted.root.querySelector<HTMLDialogElement>("dialog.leave-question");
}

function shortcutList(mounted: Mounted): Element | null {
  return mounted.root.querySelector(".shortcut-list");
}

/** A `keydown` at the element with the focus, as a real key press is. */
async function press(key: string): Promise<void> {
  const target = document.activeElement ?? document.body;
  target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  await settle();
}

/** Compose, opened from the Library, with a name typed: leaving it asks. */
async function composing(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Compose a template");
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]');
  if (input === null) {
    throw new Error("no name field");
  }
  input.value = "draft";
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
  return mounted;
}

function filterFocused(): boolean {
  return document.activeElement instanceof HTMLInputElement && document.activeElement.type === "search";
}

describe("keys while the leave question is shown", () => {
  it("leaves ? and the other shortcuts to rest, and Stay keeps the screen as it was", async () => {
    app = await composing();
    await click(app.root, "Library");
    await press("?");
    expect(shortcutList(app)).toBeNull();
    await press("p");
    expect(question(app)).not.toBeNull();
    await click(app.root, "Stay");
    expect(shortcutList(app)).toBeNull();
    expect(heading(app)).toContain("Compose a template");
  });

  it("closes only the question on Esc, an open shortcut list stays", async () => {
    app = await composing();
    await press("?");
    await click(app.root, "Projects");
    expect(question(app)).not.toBeNull();
    await press("Escape");

    expect(question(app)).toBeNull();
    expect(shortcutList(app)).not.toBeNull();
    expect(heading(app)).toContain("Compose a template");
  });

  it("focuses the Library's filter after f asked and the user leaves", async () => {
    app = await composing();
    await press("f");
    expect(question(app)).not.toBeNull();
    expect(filterFocused()).toBe(false);

    await click(app.root, "Leave without saving");
    expect(heading(app)).toContain("Library");
    expect(filterFocused()).toBe(true);
  });

  it("focuses no filter after f asked and the user stays", async () => {
    app = await composing();
    await press("f");
    await click(app.root, "Stay");

    expect(heading(app)).toContain("Compose a template");
    expect(filterFocused()).toBe(false);
  });
});
