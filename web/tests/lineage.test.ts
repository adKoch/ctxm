// What a template inherits from (REQ-006 §2a) on the Library cards and the template's page: direct links, links
// through another template and forked-from sources, each with its own word and colour; names open templates. The
// sections opening and closing (amendment 1): `lineage-sections.test.ts`.

import { afterEach, describe, expect, it } from "vitest";
import type { ContractStub } from "../stub/contract.ts";
import {
  click,
  control,
  heading,
  labelled,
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

/** A Library card with its indirect section opened, so every ancestor is listed. */
async function openedCard(mounted: Mounted, name: string): Promise<HTMLElement> {
  const card = labelled(mounted.root, `template ${name}`);
  await click(card, "Inherits indirectly from");
  return card;
}

/** Each listed ancestor's text, its whitespace made single spaces. */
function lines(root: HTMLElement): string[] {
  return texts(root, ".lineage li").map((line) => line.replace(/\s+/g, " ").trim());
}

function badgeClasses(root: HTMLElement): string[] {
  return [...root.querySelectorAll(".lineage .badge")].map((badge) => badge.className);
}

describe("the Library cards", () => {
  it("lists direct and indirect links with different words and colours", async () => {
    app = await library(await linkedStub(CHAIN));

    const gameCode = await openedCard(app, "game-code");
    expect(lines(gameCode)).toEqual(["direct agents-metawork", "indirect agents-base via agents-metawork"]);
    const [direct, indirect] = badgeClasses(gameCode);
    expect(direct).not.toBe(indirect);
  });

  it("shows a template reached directly and through a link once, as direct", async () => {
    app = await library(await linkedStub([...CHAIN, ["game-code", ["agents-metawork", "agents-base"]]]));

    const gameCode = labelled(app.root, "template game-code");
    expect(lines(gameCode)).toEqual(["direct agents-metawork", "direct agents-base"]);
    expect(gameCode.textContent).not.toContain("Inherits indirectly from");
  });

  it("lists the sources of a join by copy as forked, in a third colour, in the direct section", async () => {
    const stub = await linkedStub(CHAIN);
    const sources = [
      { template: "agents-metawork", follow: true },
      { template: "claude-base", follow: false },
      { template: "markdown", follow: false },
    ];
    await recordingClient(stub).api.composeTemplate({ name: "joined", sources });
    app = await library(stub);

    const joined = await openedCard(app, "joined");
    expect(lines(labelled(joined, "inherits directly from"))).toEqual([
      "direct agents-metawork",
      expect.stringMatching(/^forked claude-base at \w+$/),
      expect.stringMatching(/^forked markdown at \w+$/),
    ]);
    expect(lines(labelled(joined, "inherits indirectly from"))).toEqual(["indirect agents-base via agents-metawork"]);
    expect(new Set(badgeClasses(joined)).size).toBe(3);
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
    app = await library(await linkedStub([...CHAIN, ["game\u{a0}art", ["agents-metawork"]]]));
    await click(app.root, "game\\u{a0}art");
    const section = labelled(app.root, "inherits from");
    await click(section, "Inherits indirectly from");

    expect(texts(section, "h3")).toEqual(["Inherits directly from", "Inherits indirectly from"]);
    expect(lines(section)).toEqual([
      "direct agents-metawork",
      "forked art at 3f2c1a9 (not in the library)",
      "indirect agents-base via agents-metawork",
    ]);
    expect(texts(section, ".lineage button")).toEqual(["agents-metawork", "agents-base"]);

    control(section, "agents-base").click();
    await settle();
    expect(heading(app)).toBe("Template agents-base");
  });
});

describe("a template with nothing to list", () => {
  it("shows no inherits-from section on its card or its page", async () => {
    app = await library(await linkedStub(CHAIN));
    expect(labelled(app.root, "template agents-base").querySelector(".inherits")).toBeNull();

    await click(app.root, "agents-base");
    expect(heading(app)).toBe("Template agents-base");
    expect(app.root.querySelector('[aria-label="inherits from"]')).toBeNull();
    expect(app.root.textContent).not.toContain("Inherits");
  });
});
