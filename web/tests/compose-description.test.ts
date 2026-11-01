// A new template's description in Compose (REQ-003 §2.3): written as Markdown, previewed rendered, shown on the review,
// sent with the template and stored; none sent when nothing was written. Against the contract stub.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { HOSTILE_MARKDOWN } from "../stub/examples.ts";
import { click, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

const WRITTEN = "# Game art\n\nShared **rules** for art projects.\n";

async function composingRust(): Promise<Mounted> {
  const mounted = mountApp({ nonce: "n0nce" });
  await settle();
  await click(mounted.root, "Compose");
  const input = mounted.root.querySelector<HTMLInputElement>('input[name="name"]') as HTMLInputElement;
  input.value = "game-art";
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await click(mounted.root, "add rust");
  return mounted;
}

async function write(mounted: Mounted, text: string): Promise<void> {
  const view = EditorView.findFromDOM(mounted.root.querySelector(".cm-editor") as HTMLElement) as EditorView;
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
  await settle();
}

function sentBody(mounted: Mounted): Record<string, unknown> {
  const call = mounted.calls.find((each) => each.url.endsWith("/api/v1/templates/compose"));
  return JSON.parse(String(call?.init.body));
}

const article = (mounted: Mounted, label: string) => mounted.root.querySelector(`article[aria-label="${label}"]`);

describe("a description while composing", () => {
  it("previews what was written rendered, and keeps the text when switched back", async () => {
    app = await composingRust();
    await write(app, WRITTEN);

    await click(app.root, "Preview");
    const preview = article(app, "preview of the new template's description");
    expect(preview?.querySelector("h3")?.textContent).toBe("Game art");
    expect(preview?.querySelector("strong")?.textContent).toBe("rules");

    await click(app.root, "Write");
    const view = EditorView.findFromDOM(app.root.querySelector(".cm-editor") as HTMLElement);
    expect(view?.state.doc.toString()).toBe(WRITTEN);
  });

  it("shows on the review, is sent as written, and is stored with the template", async () => {
    app = await composingRust();
    await write(app, WRITTEN);
    await click(app.root, "Review");
    expect(article(app, "the new template's description")?.querySelector("h3")?.textContent).toBe("Game art");

    await click(app.root, "Store the template");
    expect(sentBody(app).description).toBe(WRITTEN);
    expect(article(app, "description of game-art")?.querySelector("strong")?.textContent).toBe("rules");
  });

  it("outlasts going back from the review to change the sources", async () => {
    app = await composingRust();
    await write(app, WRITTEN);
    await click(app.root, "Review");
    await click(app.root, "Change");

    const view = EditorView.findFromDOM(app.root.querySelector(".cm-editor") as HTMLElement);
    expect(view?.state.doc.toString()).toBe(WRITTEN);
  });

  it("sends no description when nothing but spaces was written", async () => {
    app = await composingRust();
    await write(app, "  \n");
    await click(app.root, "Review");
    expect(app.root.querySelector(".confirm")?.textContent).toContain("No description.");

    await click(app.root, "Store the template");
    expect(sentBody(app)).not.toHaveProperty("description");
  });

  it("previews hostile Markdown as text, running nothing", async () => {
    app = await composingRust();
    await write(app, HOSTILE_MARKDOWN);
    await click(app.root, "Preview");

    const preview = article(app, "preview of the new template's description");
    expect(preview?.querySelector("script, [onerror], [onclick]")).toBeNull();
    expect(app.root.querySelector(".cm-editor")).toBeNull();
  });
});
