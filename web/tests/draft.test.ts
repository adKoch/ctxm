// The draft screen (REQ-009 §2.4, §2a.7) on the stub's draft, the contract's `addingNix` plus the stub's own files:
// every resulting file, an opened file's lines each marked in words, its difference to the disk, the file the draft
// leaves behind, the library moved since the draft, and a project without a draft.

import { afterEach, describe, expect, it } from "vitest";
import { DRAFT_HOSTILE_FILE, GAME, LINKED_TEMPLATE, SEVERAL } from "../stub/contract.ts";
import { click, type Mounted, noteSaying, openAddress, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function draftOf(project: string): Promise<Mounted> {
  return openAddress(`#/project/${encodeURIComponent(project)}/draft`);
}

/** Each line's source, as its badge says it. */
function sources(root: HTMLElement): string[] {
  return texts(root, ".marked-lines .source").map((text) => text.trim());
}

/** The text of the status note that says the library moved since the draft, or "" when there is none. */
function libraryChangedNote(root: HTMLElement): string {
  return noteSaying(root, "status", "The library changed since the draft was made") ?? "";
}

function row(root: HTMLElement, path: string): Element | undefined {
  return [...root.querySelectorAll(".drafted tbody tr")].find(
    (candidate) => candidate.querySelector(".path")?.textContent?.trim() === path,
  );
}

describe("the draft screen", () => {
  it("lists every resulting file, the draft's templates in order and its own files", async () => {
    app = await draftOf(SEVERAL);

    expect(texts(app.root, ".drafted .path").map((text) => text.trim())).toEqual([
      "CLAUDE.md",
      "docs.md",
      DRAFT_HOSTILE_FILE,
      ".env",
    ]);
    expect(texts(app.root, ".templates li").map((text) => text.trim())).toEqual(["game-code", "nix"]);
    expect(texts(app.root, ".own li").map((text) => text.trim())).toEqual(["CLAUDE.md"]);
  });

  it("marks every line of an opened file by its template or the project's own, in words", async () => {
    app = await draftOf(SEVERAL);
    await click(app.root, "show CLAUDE.md");

    expect(sources(app.root)).toEqual(["game-code", "game-code", "nix", "nix", "the project's own"]);
    expect(texts(app.root, ".marked-lines .text")).toEqual(["# Game", "Game rules.", "# Nix", "Use nix.", "Ours."]);
    expect(texts(app.root, ".diff .line")).toContain("+Ours.");
  });

  it("says the library moved since the draft, with both commits", async () => {
    app = await draftOf(SEVERAL);

    const note = libraryChangedNote(app.root);
    expect(note).toContain("3f2c1a9e0b7d");
    expect(note).toContain("9a8b7c6d5e4f");
  });

  // catches: the note naming no template that follows the library, or one the draft pins, or a stray space before
  // its full stop.
  it("names the templates that follow the library in the library-changed note", async () => {
    app = await draftOf(SEVERAL);

    const note = libraryChangedNote(app.root);
    expect(note.replace(/\s+/g, " ")).toContain("Templates that follow the library: nix.");
  });

  it("marks the file a dropped template leaves behind as no longer managed, unchanged on disk", async () => {
    app = await draftOf(SEVERAL);
    expect(row(app.root, "docs.md")?.querySelector(".unmanaged")?.textContent).toBe("kept as it is; no longer managed");
    expect(row(app.root, "CLAUDE.md")?.querySelector(".unmanaged")).toBeNull();

    await click(app.root, "show docs.md");
    expect(noteSaying(app.root, "note", "kept as it is; no longer managed")).toContain(
      "kept as it is; no longer managed",
    );
    expect(sources(app.root)).toEqual(["already in the file"]);
    expect(app.root.querySelector(".no-difference")).not.toBeNull();
  });

  it("names a linked template's line and shows hidden characters escaped", async () => {
    app = await draftOf(SEVERAL);
    await click(app.root, `show ${DRAFT_HOSTILE_FILE}`);

    expect(sources(app.root).slice(0, 2)).toEqual([LINKED_TEMPLATE, "the project's own"]);
    const text = texts(app.root, ".marked-lines .text").join("\n");
    expect(text).toContain("an RLO \\u{202e} here, a ZWSP \\u{200b} here");
    expect(text).not.toContain(String.fromCodePoint(0x202e));
  });

  it("withholds a denylisted file's lines and difference", async () => {
    app = await draftOf(SEVERAL);
    await click(app.root, "show .env");

    expect(app.root.querySelector(".withheld")?.textContent).toContain("ctxm draft show");
    expect(app.root.querySelector(".marked-lines, .diff")).toBeNull();
  });

  it("names the command that applies exactly this plan", async () => {
    app = await draftOf(SEVERAL);

    expect(app.root.querySelector(".command")?.textContent).toBe(
      "ctxm apply --yes 5c1d0e2f3a4b5c6d7e8f90112233445566778899aabbccddeeff001122334455",
    );
    expect(app.root.querySelector("form, input, textarea, [contenteditable='true']")).toBeNull();
  });

  it("says when the project has no draft", async () => {
    app = await draftOf(GAME);

    expect(app.root.querySelector(".no-draft")?.textContent).toContain("This project has no draft");
    expect(app.root.querySelector('[role="alert"]')).toBeNull();
  });
});
