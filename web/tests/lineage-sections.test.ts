// The inherits-from list in two sections that open and close (REQ-006 amendment 1): "Inherits directly from" open
// and "Inherits indirectly from" closed at first, each card on its own, nothing kept across a reload.

import { afterEach, describe, expect, it } from "vitest";
import type { ContractStub } from "../stub/contract.ts";
import { button, click, labelled, linkedStub, type Mounted, mountApp, reloadApp, settle, texts } from "./helpers.ts";

const CHAINS: [string, string[]][] = [
  ["agents-base", []],
  ["agents-metawork", ["agents-base"]],
  ["game-code", ["agents-metawork"]],
  ["game-art", ["agents-metawork"]],
];

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

async function library(stub: ContractStub): Promise<Mounted> {
  const mounted = mountApp({ stub });
  await settle();
  return mounted;
}

function card(name: string): HTMLElement {
  return labelled((app as Mounted).root, `template ${name}`);
}

/** The names a card or page lists, in order. */
function listed(root: HTMLElement): string[] {
  return texts(root, ".lineage li > :is(.name, button) .shown").map((name) => name.trim());
}

function expanded(root: HTMLElement, title: string): string | null {
  return button(root, title).getAttribute("aria-expanded");
}

describe("a Library card", () => {
  it("shows the direct section open and the indirect one closed at first", async () => {
    app = await library(await linkedStub(CHAINS));

    expect(texts(card("game-code"), "h4")).toEqual(["Inherits directly from", "Inherits indirectly from"]);
    expect(expanded(card("game-code"), "Inherits directly from")).toBe("true");
    expect(expanded(card("game-code"), "Inherits indirectly from")).toBe("false");
    expect(listed(card("game-code"))).toEqual(["agents-metawork"]);
  });

  it("opens and closes each section on a click, and only on that card", async () => {
    app = await library(await linkedStub(CHAINS));

    await click(card("game-code"), "Inherits indirectly from");
    expect(listed(card("game-code"))).toEqual(["agents-metawork", "agents-base"]);
    expect(card("game-code").textContent).toMatch(/agents-base\s+via\s+agents-metawork/);
    expect(listed(card("game-art"))).toEqual(["agents-metawork"]);

    await click(card("game-code"), "Inherits indirectly from");
    await click(card("game-code"), "Inherits directly from");
    expect(listed(card("game-code"))).toEqual([]);
    await click(card("game-code"), "Inherits directly from");
    expect(listed(card("game-code"))).toEqual(["agents-metawork"]);
  });

  it("toggles with a real button in the heading, which the keyboard reaches and presses", async () => {
    app = await library(await linkedStub(CHAINS));

    for (const title of ["Inherits directly from", "Inherits indirectly from"]) {
      const toggle = button(card("game-code"), title);
      expect(toggle.type).toBe("button");
      expect(toggle.parentElement?.tagName).toBe("H4");
      const controlled = toggle.getAttribute("aria-controls") ?? "";
      expect(document.getElementById(controlled)?.closest("section")).toBe(toggle.closest("section"));
    }
  });

  it("opens with the defaults again after a reload", async () => {
    const stub = await linkedStub(CHAINS);
    app = await library(stub);
    await click(card("game-code"), "Inherits indirectly from");
    await click(card("game-art"), "Inherits directly from");

    app.close();
    app = reloadApp({ stub });
    await settle();
    expect(listed(card("game-code"))).toEqual(["agents-metawork"]);
    expect(listed(card("game-art"))).toEqual(["agents-metawork"]);
  });
});

describe("a template's page", () => {
  it("has the same two sections, the indirect one closed until clicked", async () => {
    app = await library(await linkedStub(CHAINS));
    await click(app.root, "game-code");
    const page = labelled(app.root, "inherits from");

    expect(listed(page)).toEqual(["agents-metawork"]);
    await click(page, "Inherits indirectly from");
    expect(listed(page)).toEqual(["agents-metawork", "agents-base"]);
  });

  it("shows no indirect section for a template with only direct links", async () => {
    app = await library(await linkedStub(CHAINS));
    expect(card("agents-metawork").textContent).not.toContain("Inherits indirectly from");

    await click(app.root, "agents-metawork");
    const page = labelled(app.root, "inherits from");
    expect(texts(page, "h3")).toEqual(["Inherits directly from"]);
    expect(listed(page)).toEqual(["agents-base"]);
  });
});
