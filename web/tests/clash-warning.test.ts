// The clash warning on the incoming and draft screens (REQ-010 d, behaviour `use-two-versions`), on the stub's
// `SEVERAL` project: the groups with their pins, entries and remedy, the unread word, and hostile names as text.

import { afterEach, describe, expect, it } from "vitest";
import { CLASH_HOSTILE_TEMPLATE } from "../stub/clash-cases.ts";
import { ContractStub, GAME, SEVERAL } from "../stub/contract.ts";
import { type Mounted, openAddress, reloadApp, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function screenOf(project: string, screen: "incoming" | "draft"): Promise<Mounted> {
  return openAddress(`#/project/${encodeURIComponent(project)}/${screen}`);
}

function groupTexts(root: HTMLElement): string[] {
  return texts(root, ".clash-group").map((text) => text.replace(/\s+/g, " ").trim());
}

describe("the clash warning", () => {
  // catches: the incoming screen dropping the warning, or its pins, entries or "no remedy" words.
  it("names, on the incoming screen, the two versions with their entries and no remedy", async () => {
    app = await screenOf(SEVERAL, "incoming");

    expect(app.root.querySelector("[aria-label='clash warning']")?.textContent).toContain("warning: clash");
    const [first] = groupTexts(app.root);
    expect(first).toContain("coding: version 2.0 is replaced by version 3.0");
    expect(first).toContain("coding/notes.md → coding.md");
    expect(first).toContain("No newer release removes this clash.");
  });

  // catches: the draft screen without the warning, its remedy, or a commit pin shown as a version.
  it("names, on the draft screen, the release that removes a clash and a commit pin as a commit", async () => {
    app = await screenOf(SEVERAL, "draft");

    const [remedied, atCommit] = groupTexts(app.root);
    expect(remedied).toContain("Moving to python@1.1 removes it; that release links coding@3.0.");
    expect(atCommit).toContain("commit 3f2c1a9e0b7d is replaced by");
    expect(atCommit).toContain("No newer release removes this clash.");
  });

  // catches: hostile names (markup, RLO, ZWSP) of a clash, or of a remedy's `links`, shown raw or as markup.
  it("shows hostile names, a remedy's links too, as escaped text and no markup", async () => {
    app = await screenOf(SEVERAL, "draft");

    const hostile = groupTexts(app.root).at(-1);
    expect(hostile).toContain(`${CLASH_HOSTILE_TEMPLATE.replaceAll('"', '\\"')}: version 2.0`);
    expect(hostile).toContain("rules/invoice\\u{202e}exe.md → zero\\u{200b}width.md");
    expect(hostile).toContain("Moving to zero\\u{200b}width@1.1");
    expect(hostile).toContain('that release links <img src=x onerror=\\"alert(1)\\">@3.0');
    expect(app.root.querySelector(".clash-groups img")).toBeNull();
  });

  // catches: the hostile name of an incoming clash rendered as markup on the incoming screen.
  it("shows hostile names of an update's clash as text", async () => {
    app = await screenOf(SEVERAL, "incoming");

    expect(groupTexts(app.root).at(-1)).toContain("rules/invoice\\u{202e}exe.md → zero\\u{200b}width.md");
    expect(app.root.querySelector(".clash-groups img")).toBeNull();
  });

  // catches: clashes that could not be read shown as no warning, or as "nothing clashes".
  it("says in words that clashes were not read, on both screens", async () => {
    const stub = new ContractStub();
    stub.projects.loseClashes(SEVERAL);
    for (const screen of ["incoming", "draft"] as const) {
      window.history.replaceState(null, "", `#/project/${encodeURIComponent(SEVERAL)}/${screen}`);
      app = reloadApp({ stub });
      await settle();

      const note = app.root.querySelector(".clashes-unread");
      expect(note?.getAttribute("role")).toBe("status");
      expect(note?.textContent).toContain("clashes not read");
      expect(note?.textContent?.replace(/\s+/g, " ")).toContain("does not mean nothing clashes");
      expect(app.root.querySelector(".clash-group")).toBeNull();
      app.close();
    }
  });

  // catches: a plan with nothing that clashes showing a warning.
  it("shows nothing for a plan whose templates do not clash", async () => {
    app = await screenOf(GAME, "incoming");

    expect(app.root.querySelector("[aria-label='clash warning'], .clashes-unread")).toBeNull();
  });
});
