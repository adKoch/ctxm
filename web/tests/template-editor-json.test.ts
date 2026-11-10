// JSON merge types on every web surface (TSK-108, REQ-005 §1.1): the editor offers and saves `json-merge` and
// `json-override`, and the client types, the editor's choice and the stub list what the contract lists.

import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { parse } from "yaml";
import type { AuthorRequest, MergeType, Warning } from "../src/lib/api/types.ts";
import { MERGE_TYPES } from "../src/lib/template-editor/draft.ts";
import { MERGE_TYPES as STUB_MERGE_TYPES } from "../stub/author-checks.ts";
import { CONTRACT_PATH } from "../stub/examples.ts";
import { click, heading, type Mounted, mountApp, settle } from "./helpers.ts";

const SETTINGS = ".claude/settings.json";

// Each `Record` names every word of its type and no other, so a word missing on either side fails the type check.
const CLIENT_MERGE_TYPES: Record<MergeType, true> = {
  replace: true,
  "skip-if-exists": true,
  append: true,
  prepend: true,
  "append-unique": true,
  "markdown-merge": true,
  "markdown-replace": true,
  "toml-merge": true,
  "toml-override": true,
  "json-merge": true,
  "json-override": true,
};
const CLIENT_WARNINGS: Record<Warning, true> = {
  exists: true,
  "no-merge-type": true,
  "existing-invalid-toml": true,
  "existing-invalid-json": true,
  "existing-not-utf8": true,
  "fragment-invalid-toml": true,
  "fragment-invalid-json": true,
  "fragment-not-utf8": true,
};

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function contractEnum(schema: string): string[] {
  const document = parse(readFileSync(CONTRACT_PATH, "utf8"));
  return document.components.schemas[schema].enum;
}

/** Sets a field as the user would: an `input`, then a `change`. */
async function choose(mounted: Mounted, label: string, value: string): Promise<void> {
  const input = mounted.root.querySelector(`:is(input, select)[aria-label="${label}"], input[name="${label}"]`);
  if (!(input instanceof HTMLInputElement || input instanceof HTMLSelectElement)) {
    throw new Error(`no field ${label}`);
  }
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  input.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

async function newSettingsTemplate(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "New template");
  await choose(mounted, "name", "settings");
  await click(mounted.root, "Add a file");
  await choose(mounted, "target of file 1", SETTINGS);
  return mounted;
}

function offered(mounted: Mounted): string[] {
  const options = mounted.root.querySelectorAll('select[aria-label="merge type of file 1"] option');
  return [...options].map((option) => (option as HTMLOptionElement).value);
}

function saved(mounted: Mounted): AuthorRequest {
  const call = mounted.calls.find((sent) => sent.url.endsWith("/templates/new"));
  return JSON.parse(String(call?.init.body));
}

describe("the JSON merge types", () => {
  it.each([
    "json-merge",
    "json-override",
  ])("are offered for a JSON target, and a save with %s is stored", async (mergeType) => {
    app = await newSettingsTemplate();
    expect(offered(app)).toEqual(expect.arrayContaining(["json-merge", "json-override"]));
    await choose(app, "merge type of file 1", mergeType);
    await click(app.root, "Save");

    expect(saved(app).entries[0]).toMatchObject({ kind: "written", target: SETTINGS, mergeType });
    expect(heading(app)).toBe("Template settings");
  });

  it("are listed alike by the contract, the client types, the editor's choice and the stub", () => {
    const contract = contractEnum("MergeType");
    expect(contract).toEqual(expect.arrayContaining(["json-merge", "json-override"]));
    expect(Object.keys(CLIENT_MERGE_TYPES)).toEqual(contract);
    expect(MERGE_TYPES).toEqual(contract);
    expect(STUB_MERGE_TYPES).toEqual(contract);
  });

  it("have warning words the contract and the client types share", () => {
    const contract = contractEnum("Warning");
    expect(contract).toEqual(expect.arrayContaining(["existing-invalid-json", "fragment-invalid-json"]));
    expect(Object.keys(CLIENT_WARNINGS)).toEqual(contract);
  });
});
