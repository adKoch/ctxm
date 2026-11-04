// Ordering Compose's sources (REQ-003 §2.4): by the keyboard on a source's ⋮⋮ handle, by dragging the handle, and the
// order sent being the order shown. No shortcut fires while a source moves (REQ-002 §2.3).

import { afterEach, describe, expect, it } from "vitest";
import { dropIndex, moved } from "../src/lib/compose/order.ts";
import { button, click, heading, type Mounted, mountApp, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** The stub's hostile zero-width-space template: as shown (its hidden character escaped), and as sent. */
const ZWSP = "zero\\u{200b}width";
const ZWSP_RAW = `zero${String.fromCodePoint(0x200b)}width`;
const THREE = ["rust", "claude-base", ZWSP];

/** Compose with the name `game-art` and three sources added in this order. */
async function composingThree(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Compose");
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]') as HTMLInputElement;
  input.value = "game-art";
  input.dispatchEvent(new Event("input", { bubbles: true }));
  for (const source of THREE) {
    await click(mounted.root, `add ${source}`);
  }
  return mounted;
}

const order = (mounted: Mounted) => texts(mounted.root, ".sources .name");
const announced = (mounted: Mounted) => mounted.root.querySelector(".announced")?.textContent ?? "";

/** A key pressed with the focus on `target`, as the browser sends it; answers whether a handler took it. */
async function press(target: Element, key: string): Promise<boolean> {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
  target.dispatchEvent(event);
  await settle();
  return event.defaultPrevented;
}

function pointer(type: string, target: EventTarget, clientY: number): void {
  target.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, button: 0, clientY }));
}

/** Gives each source's row a box 40 px high, one under the other, as a browser would lay them out. */
function layOut(mounted: Mounted): void {
  for (const [at, row] of [...mounted.root.querySelectorAll<HTMLElement>(".sources > li")].entries()) {
    row.getBoundingClientRect = () => new DOMRect(0, at * 40, 300, 40);
  }
}

describe("moving a source with the keyboard", () => {
  it("lifts it with Space, moves it one place per arrow, drops it with Space, and says so", async () => {
    app = await composingThree();
    const handle = button(app.root, "move claude-base");
    handle.focus();

    await press(handle, " ");
    expect(announced(app)).toMatch(/^Moving claude-base, position 2 of 3\./);
    await press(handle, "ArrowUp");
    expect(order(app)).toEqual(["claude-base", "rust", ZWSP]);
    expect(announced(app)).toBe("Moved claude-base, position 1 of 3.");
    expect(document.activeElement).toBe(button(app.root, "move claude-base"));
    await press(button(app.root, "move claude-base"), " ");

    expect(announced(app)).toBe("Dropped claude-base, position 1 of 3.");
    await press(button(app.root, "move claude-base"), "ArrowDown");
    expect(order(app)).toEqual(["claude-base", "rust", ZWSP]);
  });

  it("puts it back where it was on Escape", async () => {
    app = await composingThree();
    const handle = button(app.root, "move rust");
    await press(handle, " ");
    await press(handle, "ArrowDown");
    await press(button(app.root, "move rust"), "ArrowDown");
    expect(order(app)).toEqual(["claude-base", ZWSP, "rust"]);

    await press(button(app.root, "move rust"), "Escape");
    expect(order(app)).toEqual(THREE);
    expect(announced(app)).toBe("Put back rust, position 1 of 3.");
  });

  it("fires no shortcut while a source moves", async () => {
    app = await composingThree();
    const handle = button(app.root, "move rust");
    await press(handle, " ");

    expect(await press(handle, "l")).toBe(true);
    expect(heading(app)).toContain("Compose a template");
    expect(order(app)).toEqual(THREE);
  });
});

describe("dragging a source by its handle", () => {
  it("moves the third above the first, and sends the order shown", async () => {
    app = await composingThree();
    layOut(app);
    pointer("pointerdown", button(app.root, `move ${ZWSP}`), 100);
    pointer("pointermove", window, 10);
    pointer("pointerup", window, 10);
    await settle();

    expect(order(app)).toEqual([ZWSP, "rust", "claude-base"]);
    expect(announced(app)).toBe(`Dropped ${ZWSP}, position 1 of 3.`);
    await click(app.root, "Review");
    await click(app.root, "Store the template");
    const call = app.calls.find((each) => each.url.endsWith("/api/v1/templates/compose"));
    const sent = JSON.parse(String(call?.init.body)).sources.map((source: { template: string }) => source.template);
    expect(sent).toEqual([ZWSP_RAW, "rust", "claude-base"]);
  });

  it("puts the source back on Escape, and no key is a shortcut while dragging", async () => {
    app = await composingThree();
    layOut(app);
    pointer("pointerdown", button(app.root, "move rust"), 20);
    pointer("pointermove", window, 115);
    await settle();
    expect(order(app)).toEqual(["claude-base", ZWSP, "rust"]);

    expect(await press(document.body, "p")).toBe(true);
    await press(document.body, "Escape");
    pointer("pointermove", window, 10);
    await settle();
    expect(order(app)).toEqual(THREE);
    expect(heading(app)).toContain("Compose a template");
  });
});

describe("the edges of a move", () => {
  it("says a source is already first or last when an arrow cannot move it", async () => {
    app = await composingThree();
    const handle = button(app.root, "move rust");
    await press(handle, " ");
    await press(handle, "ArrowUp");

    expect(order(app)).toEqual(THREE);
    expect(announced(app)).toBe("rust, position 1 of 3: already the first.");
  });

  it("gives the focus back to the dragged source's handle after the drop", async () => {
    app = await composingThree();
    layOut(app);
    pointer("pointerdown", button(app.root, "move rust"), 20);
    pointer("pointermove", window, 115);
    pointer("pointerup", window, 115);
    await settle();

    expect(document.activeElement).toBe(button(app.root, "move rust"));
  });

  it("stops following the pointer when the screen goes away mid-drag", async () => {
    app = await composingThree();
    layOut(app);
    pointer("pointerdown", button(app.root, "move rust"), 20);
    await click(app.root, "Library");
    await click(app.root, "Leave without saving");

    const errors: unknown[] = [];
    window.addEventListener("error", (event) => errors.push(event.error));
    pointer("pointermove", window, 115);
    await press(document.body, "p");

    expect(errors).toEqual([]);
    expect(heading(app)).toContain("Projects");
  });
});

describe("the order's arithmetic", () => {
  it("moves an item to the index it has afterwards", () => {
    expect(moved(["a", "b", "c"], 2, 0)).toEqual(["c", "a", "b"]);
    expect(moved(["a", "b", "c"], 0, 2)).toEqual(["b", "c", "a"]);
    expect(moved(["a", "b", "c"], 0, 3)).toEqual(["a", "b", "c"]);
  });

  it("drops a dragged item after every other one whose middle is above the pointer", () => {
    const middles = [20, 60, 100];
    expect(dropIndex(middles, 2, 10)).toBe(0);
    expect(dropIndex(middles, 2, 30)).toBe(1);
    expect(dropIndex(middles, 0, 59)).toBe(0);
    expect(dropIndex(middles, 0, 61)).toBe(1);
    expect(dropIndex(middles, 0, 500)).toBe(2);
  });
});
