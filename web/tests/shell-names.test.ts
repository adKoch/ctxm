// Hostile names in the frame: a project or template name with an RLO, a ZWSP or markup shows in the breadcrumb in
// the server's shown form, as text, as on the screens of 0.1 (REQ-002 §3).

import { afterEach, describe, expect, it } from "vitest";
import { lastPart } from "../src/lib/shell/trail.ts";
import { HOSTILE, HOSTILE_FILE, HOSTILE_PROJECT, label } from "../stub/contract.ts";
import { type Mounted, openAddress } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function names(mounted: Mounted): string[] {
  return [...mounted.root.querySelectorAll('nav[aria-label="Breadcrumb"] .shown')].map(
    (name) => name.textContent ?? "",
  );
}

const RLO = String.fromCodePoint(0x202e);
const ZWSP = String.fromCodePoint(0x200b);

describe("hostile names in the breadcrumb", () => {
  for (const name of Object.values(HOSTILE)) {
    it(`shows the template ${label(name).shown} by its shown form`, async () => {
      app = await openAddress(`#/template/${encodeURIComponent(name)}/preview`);

      expect(names(app)).toEqual([label(name).shown]);
      expect(app.root.querySelector("nav script, nav img, nav [onerror]")).toBeNull();
    });
  }

  it("shows a project path and file holding a ZWSP, an NBSP and an RLO escaped", async () => {
    const project = encodeURIComponent(HOSTILE_PROJECT);
    app = await openAddress(`#/project/${project}/conflict/${encodeURIComponent(HOSTILE_FILE)}`);

    expect(names(app)).toEqual([lastPart(label(HOSTILE_PROJECT).shown), label(HOSTILE_FILE).shown]);
    const frame = app.root.querySelector('nav[aria-label="Breadcrumb"]')?.innerHTML ?? "";
    expect(frame).not.toContain(RLO);
    expect(frame).not.toContain(ZWSP);
    expect(frame).toContain("\\u{202e}");
  });

  it("names the project by its whole shown path in the part's title", async () => {
    app = await openAddress(`#/project/${encodeURIComponent(HOSTILE_PROJECT)}/local-diff`);

    const part = app.root.querySelector(`nav[aria-label="Breadcrumb"] a[href^="#/project/"]`);
    expect(part?.getAttribute("title")).toBe(label(HOSTILE_PROJECT).shown);
  });
});

describe("the last part of a shown path", () => {
  it("is the name after the last slash", () => {
    expect(lastPart("/home/me/game")).toBe("game");
  });

  it("ignores a slash at the end", () => {
    expect(lastPart("/home/me/game/")).toBe("game");
  });

  it("is the whole path when it has no part", () => {
    expect(lastPart("/")).toBe("/");
  });
});
