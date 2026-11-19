// A project's templates and its own layer on the project page (REQ-009 §2.4): the templates in their order, every
// file's writers in words, "the project's own" never the lock's `.`; a project with one template reads as in 0.6, and
// the draft screen is offered only when the project has a draft.

import { afterEach, describe, expect, it } from "vitest";
import { GAME, SEVERAL } from "../stub/contract.ts";
import { click, heading, type Mounted, mountApp, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

async function openProject(path: string): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Projects");
  await click(mounted.root, path);
  return mounted;
}

/** Each file row's path and what writes it, whitespace as one space. */
function writers(root: HTMLElement): Record<string, string> {
  const rows = [...root.querySelectorAll(".files tbody tr")];
  return Object.fromEntries(
    rows.map((row) => [row.querySelector(".path")?.textContent?.trim(), oneSpaced(row.querySelector(".template"))]),
  );
}

function oneSpaced(element: Element | null): string {
  return (element?.textContent ?? "").replace(/\s+/g, " ").trim();
}

function buttonTexts(root: HTMLElement): string[] {
  return texts(root, "button").map((text) => text.trim());
}

describe("a project with several templates and its own layer", () => {
  it("lists the templates in their order", async () => {
    app = await openProject(SEVERAL);

    const applied = texts(app.root, ".applied li").map((text) => text.trim().split(" ")[0]);
    expect(applied).toEqual(["game-code", "nix"]);
    expect(app.root.textContent).toContain("In the order they apply");
  });

  it("names every file's templates and the project's own in words, never the lock's dot", async () => {
    app = await openProject(SEVERAL);

    expect(texts(app.root, ".files th")).toContain("Written by");
    expect(writers(app.root)).toEqual({
      "CLAUDE.md": "game-code, nix",
      "NOTES.md": "the project's own",
      "flake.nix": "nix, the project's own",
    });
    expect(texts(app.root, ".files .shown")).not.toContain(".");
  });

  it("opens the draft screen from the project page", async () => {
    app = await openProject(SEVERAL);
    await click(app.root, "Draft");

    expect(heading(app)).toBe(`Draft for ${SEVERAL}`);
    expect(window.location.hash).toBe(`#/project/${encodeURIComponent(SEVERAL)}/draft`);
  });
});

describe("a project with one template and no draft", () => {
  it("reads as before: one template per file under Template, and no draft to open", async () => {
    app = await openProject(GAME);

    expect(texts(app.root, ".files th")).toContain("Template");
    expect(writers(app.root)).toEqual({ "CLAUDE.md": "rust", "check.sh": "rust" });
    expect(app.root.textContent).not.toContain("In the order they apply");
    expect(buttonTexts(app.root)).not.toContain("Draft");
  });
});
