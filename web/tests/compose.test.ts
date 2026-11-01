// Compose against the contract stub: each source followed or copied (ADR-017), the request the UI sends after the user
// confirms, the new template on success, the server's refusal on failure.

import { afterEach, describe, expect, it } from "vitest";
import { click, type Mounted, mountApp, settle, texts } from "./helpers.ts";

/** The stub's hostile markup name as the server shows it: `"` escaped as `\"` (docs/api/README.md, Text). */
const MARKUP_SHOWN = '<img src=x onerror=\\"alert(1)\\">';

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** Compose with the name typed and the sources added in this order; none followed yet. */
async function composing(name: string, sources: string[]): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Compose");
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]');
  if (input === null) {
    throw new Error("no name field");
  }
  input.value = name;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  for (const source of sources) {
    await click(mounted.root, `add ${source}`);
  }
  return mounted;
}

function toggle(mounted: Mounted, shown: string): HTMLInputElement {
  const found = [...mounted.root.querySelectorAll<HTMLInputElement>('.sources input[type="checkbox"]')].find(
    (input) => input.getAttribute("aria-label") === `Follow source template changes of ${shown}`,
  );
  if (found === undefined) {
    throw new Error(`no toggle for ${shown}`);
  }
  return found;
}

async function follow(mounted: Mounted, shown: string): Promise<void> {
  toggle(mounted, shown).click();
  await settle();
}

function composeBodies(mounted: Mounted): unknown[] {
  return mounted.calls
    .filter((call) => call.url.endsWith("/api/v1/templates/compose"))
    .map((call) => JSON.parse(String(call.init.body)));
}

async function store(mounted: Mounted): Promise<void> {
  await click(mounted.root, "Review");
  await click(mounted.root, "Store the template");
}

describe("following or copying each source", () => {
  it("adds every source not followed, and offers no link or copy choice", async () => {
    app = await composing("game-art", ["rust", "claude-base"]);

    expect(toggle(app, "rust").checked).toBe(false);
    expect(toggle(app, "claude-base").checked).toBe(false);
    expect(texts(app.root, ".sources .follow")).toEqual([
      expect.stringContaining("Follow source template changes"),
      expect.stringContaining("Follow source template changes"),
    ]);
    expect(app.root.querySelector('input[type="radio"]')).toBeNull();
    expect(app.root.textContent).not.toMatch(/by link|by copy/);
  });

  it("sends exactly the sources turned on as followed, only after the user confirms", async () => {
    app = await composing("game-art", ["rust", "claude-base"]);
    await follow(app, "rust");

    await click(app.root, "Review");
    expect(composeBodies(app)).toEqual([]);
    expect(texts(app.root, ".confirm li")).toEqual([
      expect.stringMatching(/rust\s+— follows source template changes/),
      expect.stringMatching(/claude-base\s+— copied, not followed/),
    ]);
    await click(app.root, "Store the template");

    expect(composeBodies(app)).toEqual([
      {
        name: "game-art",
        sources: [
          { template: "rust", follow: true },
          { template: "claude-base", follow: false },
        ],
      },
    ]);
  });

  it("shows the new template: the followed source linked, the copied one recorded as copied from", async () => {
    app = await composing("game-art", ["rust", "claude-base"]);
    await follow(app, "rust");
    await store(app);

    expect(app.root.querySelector('[role="status"].done')?.textContent).toMatch(
      /Stored template\s+game-art\s+\(following 1 of\s+2 sources/,
    );
    expect(texts(app.root, ".items li")[0]).toMatch(/link\s+rust/);
    expect(app.root.textContent).toContain("Copied from");
    expect(app.root.textContent).toContain("claude-base@");
  });

  it("keeps the other sources' toggles when one is removed", async () => {
    app = await composing("game-art", ["rust", "claude-base"]);
    await follow(app, "claude-base");
    await click(app.root, "remove rust");

    expect(texts(app.root, ".sources .name")).toEqual(["claude-base"]);
    expect(toggle(app, "claude-base").checked).toBe(true);
  });
});

describe("refusals", () => {
  it("shows the refusal the server names, and stays on the review", async () => {
    app = await composing("rust", ["claude-base"]);
    await store(app);

    const alert = app.root.querySelector('[role="alert"]');
    expect(alert?.querySelector(".word")?.textContent).toBe("template-exists");
    expect(alert?.querySelector(".message")?.textContent).toBe("template `rust` already exists");
    expect(app.root.querySelector(".confirm")).not.toBeNull();
  });

  it("names a clash between a copied and a followed source, hostile names as text", async () => {
    app = await composing("game-art", [MARKUP_SHOWN, "claude-base"]);
    await follow(app, "claude-base");
    await store(app);

    const alert = app.root.querySelector('[role="alert"]');
    expect(alert?.querySelector(".word")?.textContent).toBe("entry-clash");
    expect(alert?.querySelector(".message")?.textContent).toContain(
      `copied source \`${MARKUP_SHOWN}\` and followed source \`claude-base\` both use the fragment`,
    );
    expect(app.root.querySelector("img, [onerror]")).toBeNull();
    expect(app.root.querySelector(".confirm")).not.toBeNull();
  });

  it("shows invisible characters the user typed in the name before sending", async () => {
    app = await composing(`game${String.fromCodePoint(0x202e)}art`, ["rust"]);
    await click(app.root, "Review");

    expect(app.root.querySelector(".typed")?.textContent).toBe("game\\u{202e}art");
  });
});
