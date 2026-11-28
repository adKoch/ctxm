// A template's page at a version (REQ-010 §2.7, A1.2): the selector, the latest by default, a released version
// read-only, and the version in the address. Against the contract stub, where `rust` has three releases.

import { afterEach, describe, expect, it } from "vitest";
import { addressOf, routeAt } from "../src/lib/routes.ts";
import { ContractStub } from "../stub/contract.ts";
import { button, click, type Mounted, openAddress, reloadApp, settle, texts } from "./helpers.ts";

const BADGE = "Released version, read-only";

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

/** The text of the selector's chosen option: what a browser shows in the closed field. */
function chosen(mounted: Mounted): string {
  const field = selector(mounted);
  return [...field.options].find((option) => option.value === field.value)?.textContent ?? "";
}

async function choose(mounted: Mounted, version: string): Promise<void> {
  const field = selector(mounted);
  field.value = version;
  field.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

/** The page at `address` on a stub whose versions list fails as an unreadable library does. */
async function openWithoutVersions(address: string): Promise<Mounted> {
  const stub = new ContractStub();
  const answer = stub.answer.bind(stub);
  const unreadable = {
    error: "library-unreadable",
    message: "the library cannot be read",
    cli: { code: 1, meaning: "error" },
  };
  stub.answer = (request) =>
    request.url.startsWith("/api/v1/templates/versions?") ? { status: 500, body: unreadable } : answer(request);
  window.history.replaceState(null, "", `/${address}`);
  const mounted = reloadApp({ stub });
  await settle();
  return mounted;
}

describe("a template's version selector", () => {
  // catches: the selector missing, unlabelled, out of the server's order, or not on the latest by default.
  it("is labelled Version, offers the latest then every version in order, and shows the latest by default", async () => {
    app = await openAddress("#/template/rust");
    const field = selector(app);
    expect(texts(field, "option")).toEqual(["Latest", "2.1-b", "2.1-a", "2.0"]);
    expect(field.value).toBe("");
    expect(app.root.textContent).not.toContain("read-only");
    button(app.root, "Edit template");
    button(app.root, "Preview flattened");
  });

  // catches: a released version offering a write the server refuses, or saying its state by colour alone.
  it("shows a released version read-only, in words, with no edit control", async () => {
    app = await openAddress("#/template/rust");
    await choose(app, "2.0");
    expect(window.location.hash).toBe("#/template/rust/version/2.0");
    expect(selector(app).value).toBe("2.0");
    expect(app.root.textContent).toContain(BADGE);
    expect(app.root.textContent).toContain("Rust projects (2.0)");
    const controls = texts(app.root, "button");
    expect(controls).not.toContain("Edit template");
    expect(controls).not.toContain("Edit");
    expect(controls).not.toContain("Preview flattened");
  });

  // catches: a released version's fragment offered as a link, which would show the library's content now as hers.
  it("shows a released version's fragments as text, not as links", async () => {
    app = await openAddress("#/template/rust/version/2.0");
    expect(app.root.textContent).toContain("rust/CLAUDE.md");
    expect(() => button(app?.root as HTMLElement, "rust/CLAUDE.md")).toThrow();
  });

  // catches: the version lost on a reload, or Back leaving the selector on the version it left.
  it("opens a released version's address after a reload, and Back returns to that version", async () => {
    app = await openAddress("#/template/rust/version/2.1-a");
    expect(selector(app).value).toBe("2.1-a");
    expect(app.root.textContent).toContain(BADGE);
    await choose(app, "");
    expect(window.location.hash).toBe("#/template/rust");
    window.history.back();
    await settle();
    expect(selector(app).value).toBe("2.1-a");
  });

  // catches: a failed versions list taking with it the only words that say which version is shown and that it is
  // read-only, and the way back to the latest.
  it("says the version shown and that it is read-only when the versions list failed, and offers the latest", async () => {
    app = await openWithoutVersions("#/template/rust/version/2.0");
    expect(app.root.querySelector('[role="alert"]')?.textContent).toContain("library-unreadable");
    expect(app.root.textContent).toContain(BADGE);
    expect(app.root.textContent).toContain("Version 2.0");
    await click(app.root, "Show the latest");
    expect(window.location.hash).toBe("#/template/rust");
    expect(app.root.textContent).not.toContain(BADGE);
  });

  // catches: an unknown version badged as a release, or the selector left showing a blank or the latest.
  it("says an unknown version in the server's words, with the selector on Version not found and no badge", async () => {
    app = await openAddress("#/template/rust/version/9.9");
    expect(app.root.querySelector('[role="alert"]')?.textContent).toContain("is no release of");
    expect(chosen(app)).toBe("Version not found");
    expect(app.root.textContent).not.toContain(BADGE);
  });

  // catches: a version outside the grammar typed into the address treated as a release before the server refused it.
  it("shows the server's invalid-version for a version outside the grammar arriving by address, and no badge", async () => {
    app = await openAddress("#/template/rust/version/2.01");
    expect(app.root.querySelector('[role="alert"]')?.textContent).toContain("invalid-version");
    expect(chosen(app)).toBe("Version not found");
    expect(app.root.textContent).not.toContain(BADGE);
  });

  // catches: a template never released offered versions it has none of.
  it("offers a template never released only the latest", async () => {
    app = await openAddress("#/template/claude-base");
    expect(texts(selector(app), "option")).toEqual(["Latest"]);
  });

  // catches: Compose a template hidden on a released version, though it writes no part of this template.
  it("offers Compose a template on a released version, and it opens the composer", async () => {
    app = await openAddress("#/template/rust/version/2.0");
    await click(app.root, "Compose a template");
    expect(window.location.hash).toBe("#/compose");
  });
});

describe("a template's address", () => {
  // catches: the version left out of the address, or the latest given a version segment.
  it("names an earlier version after `/version/`, and no version for the latest", () => {
    expect(addressOf({ kind: "template", name: "rust", version: "2.0" })).toBe("#/template/rust/version/2.0");
    expect(addressOf({ kind: "template", name: "rust" })).toBe("#/template/rust");
    expect(routeAt("#/template/rust/version/2.1-a")).toEqual({ kind: "template", name: "rust", version: "2.1-a" });
  });

  // catches: an address of the wrong shape read as a template's version.
  it("refuses an address that is not a template's or has parts left over", () => {
    for (const address of ["#/template/rust/version", "#/template/rust/edit/2.0", "#/template/rust/version/2.0/x"]) {
      expect(routeAt(address)).toBeNull();
    }
  });
});
