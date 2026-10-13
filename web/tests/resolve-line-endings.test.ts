// A resolution keeps the file's line endings: a CRLF file marked by the core (marker lines ending in LF), resolved in
// the merge view against an LF template, is sent with CRLF line breaks, its lone CR kept.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { CRLF_FILE, HOSTILE_PROJECT, label } from "../stub/contract.ts";
import { click, type Mounted, mountApp, settle } from "./helpers.ts";

const RESOLVED = "# Rules\r\nmine\r\na lone\rcarriage return\r\n";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

async function openCrlfConflict(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Projects");
  await click(mounted.root, label(HOSTILE_PROJECT).shown);
  await click(mounted.root, `resolve ${CRLF_FILE}`);
  return mounted;
}

function result(root: HTMLElement): EditorView {
  const editor = root.querySelector<HTMLElement>(".cm-merge-a");
  const view = editor === null ? null : EditorView.findFromDOM(editor);
  if (view === null) {
    throw new Error("no merge view");
  }
  return view;
}

function plannedText(mounted: Mounted): unknown {
  const plan = mounted.calls.find((call) => new URL(call.url).pathname === "/api/v1/projects/resolution/plan");
  return JSON.parse(String(plan?.init.body)).content.text;
}

describe("line endings of a resolution", () => {
  it("shows each marker line on its own, aligned with the template's side", async () => {
    app = await openCrlfConflict();

    const lines = result(app.root).state.doc.toString().split("\n");
    expect(lines.slice(0, 3)).toEqual(["# Rules", "<<<<<<< ours", "mine"]);
    expect(app.root.querySelector(".cm-merge-a")?.textContent).toContain("a lone\\u{d}carriage return");
  });

  it("sends CRLF line breaks after the markers are removed", async () => {
    app = await openCrlfConflict();
    const view = result(app.root);
    view.dispatch({ changes: { from: view.state.doc.line(2).from, to: view.state.doc.line(6).to, insert: "mine" } });
    await click(app.root, "Review the resolution");

    expect(plannedText(app)).toBe(RESOLVED);
    expect(app.root.querySelector(".review .change")?.textContent).toBe("modify");
  });

  it("sends CRLF line breaks after a chunk is taken from the LF template with the merge view's arrow", async () => {
    app = await openCrlfConflict();
    const arrows = [...app.root.querySelectorAll<HTMLButtonElement>(".cm-merge-revert button")];
    expect(arrows.length).toBeGreaterThan(0);
    for (const arrow of arrows.reverse()) {
      arrow.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    }
    await click(app.root, "Review the resolution");

    expect(plannedText(app)).toBe("# Rules\r\ntheirs\r\na lone\rcarriage return\r\n");
  });
});
