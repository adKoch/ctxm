// A template's page at a version (REQ-010 §2.7, A1.2): the selector, the latest by default, an earlier version
// read-only, and the version in the address. Against the contract stub, where `rust` has three releases.

import { afterEach, describe, expect, it } from "vitest";
import { addressOf, routeAt } from "../src/lib/routes.ts";
import { button, click, type Mounted, openAddress, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function selector(mounted: Mounted): HTMLSelectElement {
  const labels = [...mounted.root.querySelectorAll("label")];
  const found = labels.find((candidate) => candidate.querySelector("span")?.textContent === "Version");
  const field = found?.querySelector("select");
  if (field === null || field === undefined) {
    throw new Error("no version selector");
  }
  return field;
}

async function choose(mounted: Mounted, version: string): Promise<void> {
  const field = selector(mounted);
  field.value = version;
  field.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

describe("a template's version selector", () => {
  it("is labelled Version, offers the latest then every version in order, and shows the latest by default", async () => {
    app = await openAddress("#/template/rust");
    const field = selector(app);
    expect(texts(field, "option")).toEqual(["Latest", "2.1-b", "2.1-a", "2.0"]);
    expect(field.value).toBe("");
    expect(app.root.textContent).not.toContain("read-only");
    button(app.root, "Edit template");
    button(app.root, "Preview flattened");
  });

  it("shows an earlier version read-only, in words, with no edit control", async () => {
    app = await openAddress("#/template/rust");
    await choose(app, "2.0");
    expect(window.location.hash).toBe("#/template/rust/version/2.0");
    expect(selector(app).value).toBe("2.0");
    expect(app.root.textContent).toContain("Earlier version, read-only");
    expect(app.root.textContent).toContain("Rust projects (2.0)");
    const controls = texts(app.root, "button");
    expect(controls).not.toContain("Edit template");
    expect(controls).not.toContain("Edit");
    expect(controls).not.toContain("Preview flattened");
  });

  it("opens an earlier version's address after a reload, and Back returns to the latest", async () => {
    app = await openAddress("#/template/rust/version/2.1-a");
    expect(selector(app).value).toBe("2.1-a");
    expect(app.root.textContent).toContain("Earlier version, read-only");
    await choose(app, "");
    expect(window.location.hash).toBe("#/template/rust");
    window.history.back();
    await settle();
    expect(selector(app).value).toBe("2.1-a");
  });

  it("says an unknown version in the server's words and keeps the selector", async () => {
    app = await openAddress("#/template/rust/version/9.9");
    expect(app.root.querySelector('[role="alert"]')?.textContent).toContain("is no release of");
    expect(selector(app).value).toBe("");
  });

  it("offers a template never released only the latest", async () => {
    app = await openAddress("#/template/claude-base");
    expect(texts(selector(app), "option")).toEqual(["Latest"]);
    await click(app.root, "Compose a template");
  });
});

describe("a template's address", () => {
  it("names an earlier version after `/version/`, and no version for the latest", () => {
    expect(addressOf({ kind: "template", name: "rust", version: "2.0" })).toBe("#/template/rust/version/2.0");
    expect(addressOf({ kind: "template", name: "rust" })).toBe("#/template/rust");
    expect(routeAt("#/template/rust/version/2.1-a")).toEqual({ kind: "template", name: "rust", version: "2.1-a" });
  });

  it("refuses an address that is not a template's or has parts left over", () => {
    for (const address of ["#/template/rust/version", "#/template/rust/edit/2.0", "#/template/rust/version/2.0/x"]) {
      expect(routeAt(address)).toBeNull();
    }
  });
});
