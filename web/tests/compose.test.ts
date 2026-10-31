// Compose by link or copy against the contract stub: the request the UI sends after the user confirms, the new
// template on success, the server's refusal on failure.

import { afterEach, describe, expect, it } from "vitest";
import { click, type Mounted, mountApp, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

async function chooseTwo(mounted: Mounted, name: string, join: "link" | "copy"): Promise<void> {
  await click(mounted.root, "Compose");
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]');
  if (input === null) {
    throw new Error("no name field");
  }
  input.value = name;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  mounted.root.querySelector<HTMLInputElement>(`input[name="join"][value="${join}"]`)?.click();
  // Added in this order, then the second moved first: the order sent is rust, claude-base.
  await click(mounted.root, "add claude-base");
  await click(mounted.root, "add rust");
  await click(mounted.root, "move rust up");
  await settle();
}

function composeCalls(mounted: Mounted) {
  return mounted.calls.filter((call) => call.url.endsWith("/api/v1/templates/compose"));
}

describe("composing a template", () => {
  it.each(["link", "copy"] as const)("sends composeTemplate by %s only after the user confirms", async (join) => {
    app = mountApp();
    await settle();
    await chooseTwo(app, "game-art", join);
    expect(texts(app.root, ".sources .shown")).toEqual(["rust", "claude-base"]);

    await click(app.root, "Review");
    expect(composeCalls(app)).toEqual([]);
    expect(app.root.querySelector(".confirm")?.textContent).toContain(`joining by ${join}`);

    await click(app.root, "Store the template");
    const [call] = composeCalls(app);
    expect(call?.init.method).toBe("POST");
    expect(new Headers(call?.init.headers).get("Content-Type")).toBe("application/json");
    const follow = join === "link";
    expect(JSON.parse(String(call?.init.body))).toEqual({
      name: "game-art",
      sources: [
        { template: "rust", follow },
        { template: "claude-base", follow },
      ],
    });
  });

  it("shows the new template after a link", async () => {
    app = mountApp();
    await settle();
    await chooseTwo(app, "game-art", "link");
    await click(app.root, "Review");
    await click(app.root, "Store the template");

    expect(app.root.querySelector('[role="status"]')?.textContent).toMatch(/Stored template\s+game-art\s+\(by link/);
    expect(texts(app.root, ".items li")).toEqual([
      expect.stringMatching(/link\s+rust/),
      expect.stringMatching(/link\s+claude-base/),
    ]);
  });

  it("shows what a copy records", async () => {
    app = mountApp();
    await settle();
    await chooseTwo(app, "game-art", "copy");
    await click(app.root, "Review");
    await click(app.root, "Store the template");

    expect(app.root.textContent).toContain("Copied from");
    expect(app.root.textContent).toContain("rust@3f2c1a9e0b7d4c6f8a1e2b3c4d5e6f708192a3b4");
  });

  it("shows the refusal the server names, and stays on the review", async () => {
    app = mountApp();
    await settle();
    await chooseTwo(app, "rust", "link");
    await click(app.root, "Review");
    await click(app.root, "Store the template");

    const alert = app.root.querySelector('[role="alert"]');
    expect(alert?.querySelector(".word")?.textContent).toBe("template-exists");
    expect(alert?.querySelector(".message")?.textContent).toBe("template `rust` already exists");
    expect(app.root.querySelector(".confirm")).not.toBeNull();
  });

  it("shows invisible characters the user typed in the name before sending", async () => {
    app = mountApp();
    await settle();
    await chooseTwo(app, `game${String.fromCodePoint(0x202e)}art`, "link");
    await click(app.root, "Review");

    expect(app.root.querySelector(".typed")?.textContent).toBe("game\\u{202e}art");
  });
});
