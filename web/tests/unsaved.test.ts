// Asking before unsaved changes are dropped (REQ-004 §2.4): Compose, a description editor and the template editor,
// left by the sidebar, the breadcrumb, a shortcut or Back; the browser's own question before a reload. Against the
// contract stub.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { button, click, goBack, heading, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function question(mounted: Mounted): HTMLDialogElement | null {
  return mounted.root.querySelector<HTMLDialogElement>("dialog.leave-question");
}

async function typeName(mounted: Mounted, name: string): Promise<void> {
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]');
  if (input === null) {
    throw new Error("no name field");
  }
  input.value = name;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

function nameTyped(mounted: Mounted): string {
  return mounted.root.querySelector<HTMLInputElement>('input[name="name"]')?.value ?? "";
}

async function press(target: Element, key: string): Promise<void> {
  target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
  await settle();
}

/** Whether the browser would ask before the page is reloaded or closed. */
function warnsBeforeUnload(): boolean {
  const event = new Event("beforeunload", { cancelable: true });
  window.dispatchEvent(event);
  return event.defaultPrevented;
}

/** Compose, opened from the Library, with a name typed. */
async function composing(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Compose a template");
  await typeName(mounted, "draft");
  return mounted;
}

/** The template editor for a new template, opened from the Library, with a name typed. */
async function writingNew(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "New template");
  await typeName(mounted, "draft");
  return mounted;
}

describe("leaving unsaved changes", () => {
  it("asks before the sidebar leaves Compose, and Stay keeps the screen and what was typed", async () => {
    app = await composing();
    await click(app.root, "Library");

    expect(question(app)).not.toBeNull();
    expect(heading(app)).toContain("Compose a template");
    await click(app.root, "Stay");

    expect(question(app)).toBeNull();
    expect(nameTyped(app)).toBe("draft");
    expect(window.location.hash).toBe("#/compose");
  });

  it("leaves when the user chooses to drop the changes", async () => {
    app = await composing();
    await click(app.root, "Library");
    await click(app.root, "Leave without saving");

    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("Library");
  });

  it("asks before Back leaves the template editor, and Stay puts its address back", async () => {
    app = await writingNew();
    await goBack();

    expect(question(app)).not.toBeNull();
    await click(app.root, "Stay");

    expect(window.location.hash).toBe("#/new-template");
    expect(nameTyped(app)).toBe("draft");
    await goBack();
    await click(app.root, "Leave without saving");
    expect(heading(app)).toContain("Library");
  });

  it("asks before the breadcrumb leaves a changed template in the editor", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");
    await click(app.root, "Edit template");
    await click(app.root, "Add a file");
    const crumbs = app.root.querySelector('nav[aria-label="Breadcrumb"]') as HTMLElement;
    await click(crumbs, "rust");

    expect(question(app)).not.toBeNull();
    await click(app.root, "Stay");
    expect(window.location.hash).toBe("#/template/rust/edit");
    expect(app.root.querySelectorAll('[aria-label^="file "]').length).toBeGreaterThan(0);
  });

  it("asks before a shortcut leaves an edited description, answered by keyboard", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");
    await click(app.root, "Edit");
    const view = EditorView.findFromDOM(app.root.querySelector(".cm-editor") as HTMLElement) as EditorView;
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: "changed" } });
    await settle();
    await press(document.body, "p");

    const asked = question(app);
    expect(document.activeElement).toBe(button(app.root, "Stay"));
    await press(asked as HTMLDialogElement, "Escape");
    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("rust");
    expect(view.state.doc.toString()).toBe("changed");
  });

  it("lets the browser ask before a reload only while changes are unsaved", async () => {
    app = await writingNew();
    expect(warnsBeforeUnload()).toBe(true);

    await typeName(app, "");
    expect(warnsBeforeUnload()).toBe(false);
  });
});

describe("leaving without changes", () => {
  it("asks nothing when nothing was typed or the edit was cancelled", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");
    await click(app.root, "Edit");
    await click(app.root, "Cancel");
    await click(app.root, "Compose a template");
    await click(app.root, "Library");

    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("Library");
    await goBack();
    expect(heading(app)).toContain("Compose a template");
  });

  it("asks nothing after the template is saved, and Back skips the editor", async () => {
    app = await writingNew();
    await click(app.root, "Save");
    expect(heading(app)).toContain("draft");

    await goBack();
    expect(question(app)).toBeNull();
    expect(heading(app)).toContain("Library");
  });
});
