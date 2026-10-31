// The keyboard shortcuts (REQ-002 §2.3): one plain key opens a sidebar section or focuses the filter, `?` shows their
// list; a key with a modifier or typed in a field or an editor is never a shortcut.

import { afterEach, describe, expect, it } from "vitest";
import { type KeyPress, shortcutOf } from "../src/lib/shortcuts.ts";
import { GAME, label } from "../stub/contract.ts";
import { click, heading, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** Presses `key` with the focus on `target` (the page's body unless given); whether the page took it. */
async function press(key: string, target: Element = document.body, modifiers: KeyboardEventInit = {}) {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...modifiers });
  target.dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

function shortcutList(mounted: Mounted): Element | null {
  return mounted.root.querySelector('[role="dialog"][aria-labelledby="shortcuts-title"]');
}

async function opened(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  return mounted;
}

describe("shortcuts that reach the pages", () => {
  it("opens Projects, Compose and the Library with p, c and l", async () => {
    app = await opened();

    await press("p");
    expect(heading(app)).toBe("Projects");
    await press("c");
    expect(heading(app)).toMatch(/^Compose/);
    await press("l");
    expect(heading(app)).toBe("Library");
  });

  it("focuses the filter of the screen shown with f, without typing the f", async () => {
    app = await opened();
    await click(app.root, "Projects");

    expect(await press("f")).toBe(true);
    expect(document.activeElement?.getAttribute("type")).toBe("search");
    expect((document.activeElement as HTMLInputElement).value).toBe("");
    expect(heading(app)).toBe("Projects");
  });

  it("opens the Library's filter with f on a screen without one", async () => {
    app = await opened();
    await click(app.root, "Compose");
    await press("f");

    expect(heading(app)).toBe("Library");
    expect(document.activeElement?.getAttribute("aria-keyshortcuts")).toBe("f");
  });

  it("shows the list of shortcuts with ?, and hides it with Esc", async () => {
    app = await opened();
    await press("?", document.body, { shiftKey: true });

    expect(shortcutList(app)?.textContent).toContain("Open the Library");
    expect(document.activeElement?.textContent).toBe("Close");
    await press("Escape", document.activeElement ?? document.body);
    expect(shortcutList(app)).toBeNull();
  });

  it("shows the list from the sidebar's button too", async () => {
    app = await opened();
    await click(app.root, "Shortcuts");

    expect(shortcutList(app)?.textContent).toContain("Open Compose");
  });
});

describe("keys that are never shortcuts", () => {
  it("leaves keys with Ctrl, Alt or Cmd to the browser", async () => {
    app = await opened();

    for (const modifier of ["ctrlKey", "altKey", "metaKey"]) {
      expect(await press("p", document.body, { [modifier]: true })).toBe(false);
    }
    expect(heading(app)).toBe("Library");
  });

  it("types the keys in the filter box and in a compose field", async () => {
    app = await opened();
    const filter = app.root.querySelector<HTMLInputElement>('[role="search"] input');
    expect(filter).not.toBeNull();
    expect(await press("p", filter ?? document.body)).toBe(false);
    await click(app.root, "Compose");
    const field = app.root.querySelector("main input:not([type='search']), main textarea");

    expect(field).not.toBeNull();
    expect(await press("l", field ?? document.body)).toBe(false);
    expect(heading(app)).toMatch(/^Compose/);
  });

  it("types the keys in the merge view's editor", async () => {
    app = await opened();
    await click(app.root, "Projects");
    await click(app.root, label(GAME).shown);
    await click(app.root, `resolve ${label("CLAUDE.md").shown}`);
    const result = app.root.querySelector(".cm-merge-a .cm-content");

    expect(result).not.toBeNull();
    for (const key of ["l", "p", "c", "f", "?"]) {
      expect(shortcutOf(keyAt(key, result))).toBeNull();
      expect(await press(key, result ?? document.body)).toBe(false);
    }
    expect(heading(app)).toMatch(/CLAUDE\.md/);
    expect(shortcutList(app)).toBeNull();
  });
});

function keyAt(key: string, target: EventTarget | null): KeyPress {
  const plain = { ctrlKey: false, metaKey: false, altKey: false, isComposing: false, repeat: false };
  return { key, target, defaultPrevented: false, ...plain };
}
