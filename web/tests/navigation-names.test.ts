// Addresses opened by hand: names that are hard to put in an address come back as the server shows them, and an
// address of nothing says what is missing, with the way to Library or Projects and nothing written.

import { afterEach, describe, expect, it } from "vitest";
import { HOSTILE, HOSTILE_PROJECT, label, OLD_POC } from "../stub/contract.ts";
import { click, heading, type Mounted, reloadApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** A new tab at `address`, as when it is pasted or opened from a bookmark. */
async function openAddress(address: string): Promise<Mounted> {
  window.history.replaceState(null, "", `/${address}`);
  const mounted = reloadApp();
  await settle();
  return mounted;
}

describe("hard names in an address", () => {
  for (const name of Object.values(HOSTILE)) {
    it(`opens the template ${label(name).shown} from its copied address`, async () => {
      app = await openAddress(`#/template/${encodeURIComponent(name)}`);

      expect(heading(app)).toBe(`Template ${label(name).shown}`);
      expect(app.root.querySelector("h2 .shown")?.textContent).toBe(label(name).shown);
      expect(app.root.querySelector("script, [onerror]")).toBeNull();
    });
  }

  it("opens a project whose path holds slashes, NBSP, ZWSP and RLO", async () => {
    app = await openAddress(`#/project/${encodeURIComponent(HOSTILE_PROJECT)}`);

    expect(heading(app)).toBe(`Project ${label(HOSTILE_PROJECT).shown}`);
    expect(app.root.textContent).not.toContain(String.fromCodePoint(0x202e));
  });
});

describe("an address that names nothing", () => {
  const cases: [string, string][] = [
    ["#/nothing/here", "This address names no screen"],
    [`#/template/${encodeURIComponent(`gone${HOSTILE.rlo}`)}`, `no template gone${label(HOSTILE.rlo).shown}`],
    ["#/fragment/gone.md", "no fragment gone.md"],
    ["#/project/%2Fhome%2Fme%2Fgone", "No project /home/me/gone is registered"],
    [`#/project/${encodeURIComponent(OLD_POC)}/local-diff`, `project ${OLD_POC} is gone from disk`],
    ["#/project/%2Fhome%2Fme%2Fgame/conflict/gone.md", "has no managed file gone.md"],
  ];

  for (const [address, said] of cases) {
    it(`says what is missing at ${address}`, async () => {
      app = await openAddress(address);

      expect(heading(app)).toBe("Not found");
      expect(app.root.querySelector(".missing")?.textContent?.replace(/\s+/g, " ")).toContain(said);
      expect(app.calls.map((call) => call.init.method ?? "GET")).toEqual(app.calls.map(() => "GET"));
    });
  }

  it("shows every typed name through the one rule, wrapping anywhere", async () => {
    const long = "a-very-long-name-".repeat(8);
    const addresses: [string, number][] = [
      [`#/template/${encodeURIComponent(long)}`, 1],
      [`#/fragment/${encodeURIComponent(long)}.md`, 1],
      [`#/project/${encodeURIComponent(`/home/me/${long}`)}`, 1],
      [`#/project/${encodeURIComponent(OLD_POC)}/local-diff`, 1],
      [`#/project/%2Fhome%2Fme%2Fgame/conflict/${encodeURIComponent(long)}.md`, 2],
    ];
    for (const [address, names] of addresses) {
      app?.close();
      app = await openAddress(address);

      const codes = [...(app.root.querySelector(".missing")?.querySelectorAll("code") ?? [])];
      expect(codes, address).toHaveLength(names);
      for (const code of codes)
        expect([...code.classList], address).toEqual(expect.arrayContaining(["typed", "anywhere"]));
    }
  });

  it("offers the way to the Library and to Projects", async () => {
    app = await openAddress("#/template/gone");
    await click(app.root, "Go to Projects");
    expect(heading(app)).toBe("Projects");

    app.close();
    app = await openAddress("#/template/gone");
    await click(app.root, "Go to the Library");
    expect(heading(app)).toBe("Library");
  });

  it("shows markup in a missing name as text", async () => {
    app = await openAddress(`#/template/${encodeURIComponent(`x${HOSTILE.markup}`)}`);

    expect(app.root.querySelector(".missing code")?.textContent).toBe(`x${HOSTILE.markup}`);
    expect(app.root.querySelector("img, [onerror]")).toBeNull();
  });
});
