// What a template inherits from (REQ-006 §2a) on the Library cards and the template's page: direct links, links
// through another template and forked-from sources, each with its own word and colour; names open templates.

import { afterEach, describe, expect, it } from "vitest";
import type { ContractStub } from "../stub/contract.ts";
import {
  click,
  control,
  heading,
  linkedStub,
  type Mounted,
  mountApp,
  recordingClient,
  settle,
  texts,
} from "./helpers.ts";

const CHAIN: [string, string[]][] = [
  ["agents-base", []],
  ["agents-metawork", ["agents-base"]],
  ["game-code", ["agents-metawork"]],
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

async function templatePage(stub: ContractStub, name: string): Promise<Mounted> {
  const mounted = await library(stub);
  await click(mounted.root, name);
  return mounted;
}

function card(mounted: Mounted, name: string): HTMLElement {
  const found = mounted.root.querySelector<HTMLElement>(`.templates [aria-label="template ${name}"]`);
  if (found === null) {
    throw new Error(`no card for ${name}`);
  }
  return found;
}

/** Each listed ancestor's text, its whitespace made single spaces. */
function lines(root: HTMLElement): string[] {
  return texts(root, ".lineage li").map((line) => line.replace(/\s+/g, " ").trim());
}

function badgeClasses(root: HTMLElement): string[] {
  return [...root.querySelectorAll(".lineage .badge")].map((badge) => badge.className);
}

function inherits(mounted: Mounted): HTMLElement {
  const found = mounted.root.querySelector<HTMLElement>('[aria-label="inherits from"]');
  if (found === null) {
    throw new Error("no inherits-from section");
  }
  return found;
}

describe("the Library cards", () => {
  it("lists direct and indirect links with different words and colours", async () => {
    app = await library(await linkedStub(CHAIN));

    const gameCode = card(app, "game-code");
    expect(lines(gameCode)).toEqual(["direct agents-metawork", "indirect agents-base via agents-metawork"]);
    const [direct, indirect] = badgeClasses(gameCode);
    expect(direct).not.toBe(indirect);
  });

  it("shows a template reached directly and through a link once, as direct", async () => {
    app = await library(await linkedStub([...CHAIN, ["game-code", ["agents-metawork", "agents-base"]]]));

    expect(lines(card(app, "game-code"))).toEqual(["direct agents-metawork", "direct agents-base"]);
  });

  it("lists the sources of a join by copy as forked, in a third colour", async () => {
    const stub = await linkedStub(CHAIN);
    const sources = [
      { template: "agents-metawork", follow: true },
      { template: "claude-base", follow: false },
      { template: "markdown", follow: false },
    ];
    await recordingClient(stub).api.composeTemplate({ name: "joined", sources });
    app = await library(stub);

    const joined = card(app, "joined");
    expect(lines(joined)).toEqual([
      "direct agents-metawork",
      "indirect agents-base via agents-metawork",
      expect.stringMatching(/^forked claude-base at \w+$/),
      expect.stringMatching(/^forked markdown at \w+$/),
    ]);
    const classes = badgeClasses(joined);
    expect(new Set(classes).size).toBe(3);
  });

  it("keeps the filter to names: a card that lists a match is not shown", async () => {
    app = await library(await linkedStub(CHAIN));
    const field = app.root.querySelector<HTMLInputElement>('[role="search"] input');
    if (field === null) {
      throw new Error("no filter box");
    }
    field.value = "agents-base";
    field.dispatchEvent(new Event("input", { bubbles: true }));
    await settle();

    expect(texts(app.root, ".templates .card-header .shown")).toEqual(["agents-base"]);
  });
});

describe("a template's page", () => {
  it("lists every kind, opens a listed name and shows a missing source as plain text", async () => {
    app = await templatePage(await linkedStub([...CHAIN, ["game\u{a0}art", ["agents-metawork"]]]), "game\\u{a0}art");

    const section = inherits(app);
    expect(section.querySelector("h3")?.textContent).toBe("Inherits from");
    expect(lines(section)).toEqual([
      "direct agents-metawork",
      "indirect agents-base via agents-metawork",
      "forked art at 3f2c1a9 (not in the library)",
    ]);
    expect(texts(section, "button")).toEqual(["agents-metawork", "agents-base"]);

    control(section, "agents-base").click();
    await settle();
    expect(heading(app)).toBe("Template agents-base");
  });
});

describe("a template with nothing to list", () => {
  it("shows no inherits-from section on its card or its page", async () => {
    app = await library(await linkedStub(CHAIN));
    expect(card(app, "agents-base").querySelector(".inherits")).toBeNull();

    await click(app.root, "agents-base");
    expect(heading(app)).toBe("Template agents-base");
    expect(app.root.querySelector('[aria-label="inherits from"]')).toBeNull();
    expect(app.root.textContent).not.toContain("Inherits from");
  });
});
