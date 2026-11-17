// The sort next to the Library's filter and on Compose's template list (REQ-007 §2.3, §2a.1, §2a.3, §5, amendment
// 1.1): fewest inherited first by default and after a reload, the filter keeps the chosen sort, and Compose orders as
// the Library does.

import { afterEach, describe, expect, it } from "vitest";
import type { ContractStub } from "../stub/contract.ts";
import { click, linkedStub, type Mounted, mountApp, recordingClient, reloadApp, settle, texts } from "./helpers.ts";

const CHAIN: [string, string[]][] = [
  ["agents-base", []],
  ["agents-metawork", ["agents-base"]],
  ["coding", ["agents-metawork"]],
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

function sortField(mounted: Mounted): HTMLSelectElement {
  const field = mounted.root.querySelector<HTMLSelectElement>("label.sort select");
  if (field === null) {
    throw new Error("no sort field");
  }
  return field;
}

/** Picks a sort as the user would: the select's value, then a change event. */
async function sortBy(mounted: Mounted, order: string): Promise<void> {
  const field = sortField(mounted);
  field.value = order;
  field.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

async function filterBy(mounted: Mounted, text: string): Promise<void> {
  const field = mounted.root.querySelector<HTMLInputElement>('[role="search"] input');
  if (field === null) {
    throw new Error("no filter box");
  }
  field.value = text;
  field.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

function cardNames(mounted: Mounted): string[] {
  return texts(mounted.root, ".templates .card-header .shown");
}

function composeNames(mounted: Mounted): string[] {
  return texts(mounted.root, ".available .shown");
}

/** The chain's names, in the order the list shows them. */
function chainOf(names: string[]): string[] {
  return names.filter((name) => CHAIN.some(([chained]) => chained === name));
}

describe("the Library's sort", () => {
  it("offers name, fewest and most inherited, beside the filter", async () => {
    app = await library(await linkedStub(CHAIN));

    expect(app.root.querySelector('[role="search"] label.sort')?.textContent).toContain("Sort templates");
    expect(texts(sortField(app), "option")).toEqual(["Name A–Z", "Fewest inherited first", "Most inherited first"]);
  });

  it("sorts by name A–Z, puts the fewest inherited first, and the most inherited first the other way", async () => {
    app = await library(await linkedStub(CHAIN));

    await sortBy(app, "name");
    expect(cardNames(app).indexOf("coding")).toBeLessThan(cardNames(app).indexOf("rust"));
    await sortBy(app, "fewest");
    expect(chainOf(cardNames(app))).toEqual(["agents-base", "agents-metawork", "coding"]);
    expect(cardNames(app).indexOf("rust")).toBeLessThan(cardNames(app).indexOf("coding"));
    await sortBy(app, "most");
    expect(chainOf(cardNames(app))).toEqual(["coding", "agents-metawork", "agents-base"]);
    expect(cardNames(app).at(-1)).not.toBe("agents-base");
  });

  it("counts forked sources: a join of two copies following a chain sorts first by most inherited", async () => {
    const stub = await linkedStub(CHAIN);
    const sources = [
      { template: "agents-metawork", follow: true },
      { template: "claude-base", follow: false },
      { template: "markdown", follow: false },
    ];
    await recordingClient(stub).api.composeTemplate({ name: "joined", sources });
    app = await library(stub);

    await sortBy(app, "most");
    expect(cardNames(app).slice(0, 2)).toEqual(["joined", "coding"]);
  });

  it("starts fewest inherited first, keeps the sort while filtering, and goes back to fewest on a reload", async () => {
    app = await library(await linkedStub(CHAIN));
    const byDefault = cardNames(app);
    expect(sortField(app).value).toBe("fewest");
    expect(chainOf(byDefault)).toEqual(["agents-base", "agents-metawork", "coding"]);
    expect(byDefault.indexOf("claude-base")).toBeLessThan(byDefault.indexOf("rust"));
    expect(byDefault.indexOf("rust")).toBeLessThan(byDefault.indexOf("coding"));

    await sortBy(app, "most");
    await filterBy(app, "agents");
    expect(cardNames(app)).toEqual(["agents-metawork", "agents-base"]);

    const stub = app.stub;
    app.close();
    app = reloadApp({ stub });
    await settle();
    expect(sortField(app).value).toBe("fewest");
    expect(cardNames(app)).toEqual(byDefault);
  });
});

describe("Compose's sort", () => {
  it("starts fewest inherited first whatever the Library chose, and orders as the Library does", async () => {
    const stub = await linkedStub(CHAIN);
    app = await library(stub);
    const byDefault = cardNames(app);
    await sortBy(app, "name");
    const byName = cardNames(app);

    await click(app.root, "Compose a template");
    expect(sortField(app).value).toBe("fewest");
    expect(composeNames(app)).toEqual(byDefault);
    await sortBy(app, "name");
    expect(composeNames(app)).toEqual(byName);
  });
});
