// The version selector follows the page it is on (REQ-010 §2.7, web-ui rule 11): after Stay on the leave question it
// shows the version still shown, and after a version change (the selector, "Show the latest") the new selector has
// the focus, unless the user moved it meanwhile. Against the contract stub, where
// `rust` has three releases.

import { EditorView } from "@codemirror/view";
import { flushSync } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import { forgetSelectorFocus } from "../src/lib/versions/selector-focus.ts";
import { button, click, control, leaveQuestion, type Mounted, openAddress, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
  // The request is the module's own; a test that left it set must not decide the next one.
  forgetSelectorFocus();
});

/** The field labelled Version, found by its label's words as a user finds it. */
function versionField(mounted: Mounted): HTMLSelectElement {
  const label = [...mounted.root.querySelectorAll("label")].find((found) =>
    found.textContent?.trim().startsWith("Version"),
  );
  const field = label?.querySelector("select");
  if (field === null || field === undefined) {
    throw new Error(`no field labelled Version in: ${mounted.root.textContent}`);
  }
  return field;
}

/** The words of the chosen option: what the closed field shows. */
function shownChoice(field: HTMLSelectElement): string {
  return [...field.options].find((option) => option.value === field.value)?.textContent ?? "";
}

/** Chooses `version` in the focused field, as a key or a click on an option does: the value moves, then `change`. */
async function chooseFromField(mounted: Mounted, version: string): Promise<void> {
  const field = versionField(mounted);
  field.focus();
  field.value = version;
  field.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

async function replaceDescription(mounted: Mounted, text: string): Promise<void> {
  const view = EditorView.findFromDOM(mounted.root.querySelector(".cm-editor") as HTMLElement) as EditorView;
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
  await settle();
}

describe("the version selector after the leave question", () => {
  // catches: Stay leaving the selector on the version chosen while the page still shows the latest (T-5 D2).
  it("shows Latest again after Stay, with the edit and the address kept", async () => {
    app = await openAddress("#/template/rust");
    await click(app.root, "Edit");
    await replaceDescription(app, "typed by the user");
    await chooseFromField(app, "2.0");
    expect(leaveQuestion(app)).not.toBeNull();
    await click(app.root, "Stay");
    expect(shownChoice(versionField(app))).toBe("Latest");
    expect(window.location.hash).toBe("#/template/rust");
    expect(app.root.querySelector(".cm-content")?.textContent).toContain("typed by the user");
  });

  // catches: Leave without saving not opening the version chosen once the selector shows the page's version again.
  it("opens the version chosen after Leave without saving, and the selector shows it", async () => {
    app = await openAddress("#/template/rust");
    await click(app.root, "Edit");
    await replaceDescription(app, "typed by the user");
    await chooseFromField(app, "2.0");
    await click(app.root, "Leave without saving");
    expect(window.location.hash).toBe("#/template/rust/version/2.0");
    expect(shownChoice(versionField(app))).toBe("2.0");
  });
});

describe("the version selector's focus", () => {
  // catches: the focus dropped to the page after a version change, so the next arrow key does nothing (T-5 D3).
  it("keeps the focus on the selector of the version opened", async () => {
    app = await openAddress("#/template/rust");
    await chooseFromField(app, "2.1-b");
    expect(window.location.hash).toBe("#/template/rust/version/2.1-b");
    expect(document.activeElement).toBe(versionField(app));
    await chooseFromField(app, "2.1-a");
    expect(document.activeElement).toBe(versionField(app));
  });

  // catches: the focus kept for the version opened taken again by a template page opened later another way.
  it("leaves the focus alone on a template page opened from the library after a version change", async () => {
    app = await openAddress("#/template/rust");
    await chooseFromField(app, "2.1-b");
    await click(app.root, "Library");
    await click(app.root, "rust");
    expect(document.activeElement).not.toBe(versionField(app));
  });

  // catches: a change the user stayed from leaving the focus asked for, taken by a later page's selector.
  it("leaves the focus alone on a template page opened from the library after Stay", async () => {
    app = await openAddress("#/template/rust");
    await click(app.root, "Edit");
    await replaceDescription(app, "typed by the user");
    await chooseFromField(app, "2.0");
    await click(app.root, "Stay");
    await click(app.root, "Cancel");
    await click(app.root, "Library");
    await click(app.root, "rust");
    expect(document.activeElement).not.toBe(versionField(app));
  });

  // catches: "Show the latest" dropping the focus to the page as its screen goes, so the next key acts on nothing.
  it("puts the focus on the selector after Show the latest is pressed from the keyboard", async () => {
    app = await openAddress("#/template/rust/version/2.0");
    const showLatest = button(app.root, "Show the latest");
    showLatest.focus();
    // A button's Enter is its click: the browser sends one, the emulated DOM does not.
    showLatest.click();
    await settle();
    expect(window.location.hash).toBe("#/template/rust");
    expect(document.activeElement).toBe(versionField(app));
    expect(shownChoice(versionField(app))).toBe("Latest");
  });

  // catches: the selector pulling the focus back from a control the user reached while the versions list loaded.
  it("leaves the focus on a control the user moved to before the new selector was shown", async () => {
    app = await openAddress("#/template/rust");
    const field = versionField(app);
    field.focus();
    field.value = "2.1-b";
    field.dispatchEvent(new Event("change", { bubbles: true }));
    flushSync();
    const reached = control(app.root, "Library");
    reached.focus();
    await settle();
    expect(window.location.hash).toBe("#/template/rust/version/2.1-b");
    expect(document.activeElement).toBe(reached);
  });
});
