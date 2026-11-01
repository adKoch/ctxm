// A template's description on its screen (REQ-003 §2.3): shown rendered, Edit with the raw text, Save and Cancel,
// a stale save refused; and its first line in the library list. Against the contract stub.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import type { TemplateList } from "../src/lib/api/types.ts";
import { ContractStub, label } from "../stub/contract.ts";
import { HOSTILE_MARKDOWN, MARKDOWN_FILE } from "../stub/examples.ts";
import { button, click, heading, type Mounted, mountApp, settle, TOKEN } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** Saves a description straight to the stub, as another page or the CLI would: the library moves on. */
function describeElsewhere(stub: ContractStub, name: string, description: string): void {
  const list = stub.answer(request("GET", "/api/v1/templates", null)).body as TemplateList;
  const body = JSON.stringify({ name, readAt: list.commit, description });
  const answer = stub.answer(request("POST", "/api/v1/templates/description", body));
  expect(answer.status).toBe(200);
}

function request(method: string, url: string, body: string | null) {
  return { method, url, authorization: `Bearer ${TOKEN}`, contentType: "application/json", body };
}

/** The template `name`'s screen, its description set to `description` first. */
async function openDescribed(name: string, description: string): Promise<Mounted> {
  const mounted = mountApp({ nonce: "n0nce" });
  describeElsewhere(mounted.stub, name, description);
  await settle();
  await click(mounted.root, name);
  return mounted;
}

function rendered(mounted: Mounted): HTMLElement | null {
  return mounted.root.querySelector<HTMLElement>('article[aria-label="description of rust"]');
}

function editor(mounted: Mounted): EditorView {
  const found = EditorView.findFromDOM(mounted.root.querySelector(".cm-editor") as HTMLElement);
  if (found === null) {
    throw new Error("no description editor");
  }
  return found;
}

async function replaceText(mounted: Mounted, text: string): Promise<void> {
  const view = editor(mounted);
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
  await settle();
}

describe("a template's description", () => {
  it("shows rendered on its screen, and only its first line in the library list", async () => {
    app = await openDescribed("rust", MARKDOWN_FILE);

    expect(rendered(app)?.querySelector("h4")?.textContent).toBe("Rules for the project");
    expect(rendered(app)?.querySelector("table")).not.toBeNull();

    await click(app.root, "Library");
    const card = app.root.querySelector('[aria-label="template rust"] .description');
    expect(card?.textContent).toBe("# Rules for the project");
  });

  it("nests its headings one level below the card's Description heading", async () => {
    app = await openDescribed("rust", "# One\n\n## Two\n\n### Three\n\n#### Four\n");

    const card = rendered(app)?.closest(".card");
    const outline = [...(card?.querySelectorAll("h3, h4, h5, h6") ?? [])].map(
      (each) => `${each.localName} ${each.textContent}`,
    );
    expect(outline).toEqual(["h3 Description", "h4 One", "h5 Two", "h6 Three", "h6 Four"]);
  });

  it("shows its raw text on Edit and the saved text rendered on Save", async () => {
    app = await openDescribed("rust", MARKDOWN_FILE);
    await click(app.root, "Edit");
    expect(editor(app).state.doc.toString()).toBe(MARKDOWN_FILE);
    expect(rendered(app)).toBeNull();

    await replaceText(app, "# Changed\n\nA *new* text.");
    await click(app.root, "Save");

    expect(rendered(app)?.querySelector("em")?.textContent).toBe("new");
    expect(app.root.querySelector(".cm-editor")).toBeNull();
  });

  it("saves again at the commit the last save made", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");
    for (const text of ["First save.", "Second save."]) {
      await click(app.root, "Edit");
      await replaceText(app, text);
      await click(app.root, "Save");
    }

    expect(app.root.querySelector('[role="alert"]')).toBeNull();
    expect(rendered(app)?.textContent?.trim()).toBe("Second save.");
  });

  it("keeps the old text on Cancel and saves nothing", async () => {
    app = await openDescribed("rust", MARKDOWN_FILE);
    await click(app.root, "Edit");
    await replaceText(app, "thrown away");
    await click(app.root, "Cancel");

    expect(rendered(app)?.querySelector("h4")?.textContent).toBe("Rules for the project");
    expect(app.calls.some((call) => call.init.method === "POST")).toBe(false);
    expect(document.activeElement?.textContent?.trim()).toBe("Edit");
  });

  it("refuses a save after the library changed, with its reason, and keeps the text typed", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");
    await click(app.root, "Edit");
    expect(editor(app).state.doc.toString()).toBe("Rust projects");
    await replaceText(app, "my edit");
    describeElsewhere(app.stub, "rust", "changed elsewhere");
    await click(app.root, "Save");

    expect(app.root.querySelector('[role="alert"] .word')?.textContent).toBe("library-changed");
    expect(editor(app).state.doc.toString()).toBe("my edit");
  });
});

describe("a description while it is edited or shown", () => {
  it("fires no shortcut for a key typed in the editor", async () => {
    app = await openDescribed("rust", MARKDOWN_FILE);
    await click(app.root, "Edit");
    const content = app.root.querySelector(".cm-content") as HTMLElement;
    content.dispatchEvent(new KeyboardEvent("keydown", { key: "l", bubbles: true }));
    await settle();

    expect(heading(app)).toBe("Template rust");
    expect(button(app.root, "Save")).toBeDefined();
  });

  it("shows a hostile description as text, in the list and rendered", async () => {
    app = await openDescribed("rust", HOSTILE_MARKDOWN);
    const view = rendered(app) as HTMLElement;

    expect(view.querySelector("script, img, [onerror], [onclick], [style]")).toBeNull();
    expect([...view.querySelectorAll("a")].map((link) => link.getAttribute("href"))).toEqual([]);
    expect(view.textContent).not.toContain(String.fromCodePoint(0x202e));
    expect((window as { ctxmRan?: boolean }).ctxmRan).toBeUndefined();

    await click(app.root, "Library");
    expect(app.root.querySelector('[aria-label="template rust"] .description')?.textContent).toBe(
      label("# Hostile").shown,
    );
  });
});

describe("a template name the library cannot store", () => {
  it("is invalid on a read, a preview and a save in the stub, as on the server", () => {
    const stub = new ContractStub();
    const body = JSON.stringify({ name: "a/.git", readAt: "x", description: "x" });
    const answers = [
      stub.answer(request("GET", "/api/v1/templates/detail?name=a%2F.git", null)),
      stub.answer(request("GET", "/api/v1/templates/preview?name=.GIT%2Fx", null)),
      stub.answer(request("POST", "/api/v1/templates/description", body)),
    ];

    expect(answers.map(({ status, body }) => [status, (body as { error: string }).error])).toEqual([
      [400, "invalid-name"],
      [400, "invalid-name"],
      [400, "invalid-name"],
    ]);
  });
});
