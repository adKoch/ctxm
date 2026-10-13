// A resolution keeps the file's line endings: editing a CRLF file in the merge view sends CRLF content, with a lone
// CR left as it was.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { CRLF_FILE, CRLF_MARKED, HOSTILE_PROJECT, label } from "../stub/contract.ts";
import { click, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function result(root: HTMLElement): EditorView {
  const editor = root.querySelector<HTMLElement>(".cm-merge-a");
  const view = editor === null ? null : EditorView.findFromDOM(editor);
  if (view === null) {
    throw new Error("no merge view");
  }
  return view;
}

describe("line endings of a resolution", () => {
  it("sends a CRLF file's content with its CRLF endings and its lone CR kept", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "Projects");
    await click(app.root, label(HOSTILE_PROJECT).shown);
    await click(app.root, `resolve ${CRLF_FILE}`);

    const view = result(app.root);
    expect(view.state.sliceDoc()).toBe(CRLF_MARKED);
    // Lines 2 to 6 are the conflict; keep "mine" only, as a user deleting the markers would.
    view.dispatch({ changes: { from: view.state.doc.line(2).from, to: view.state.doc.line(6).to, insert: "mine" } });
    await click(app.root, "Review the resolution");

    const plan = app.calls.find((call) => new URL(call.url).pathname === "/api/v1/projects/resolution/plan");
    expect(JSON.parse(String(plan?.init.body)).content).toEqual({
      encoding: "utf-8",
      text: "# Rules\r\nmine\r\na lone\rcarriage return\r\n",
    });
    expect(app.root.querySelector(".review .change")?.textContent).toBe("modify");
  });
});
