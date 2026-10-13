// A resolution keeps the file's line endings: a CRLF file marked by the core (marker lines ending in LF, or in CRLF
// from TSK-048 on), resolved in the merge view against an LF template, is sent with CRLF line breaks, its lone CR kept;
// also after an undo or redo, and after multi-line text the browser inserts.

import { redo, undo } from "@codemirror/commands";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { fileTextOf } from "../src/lib/line-endings.ts";
import { CRLF_FILE, CRLF_MARKED, HOSTILE_FILE, HOSTILE_PROJECT, label } from "../stub/contract.ts";
import { click, type Mounted, mountApp, settle } from "./helpers.ts";

const RESOLVED = "# Rules\r\nmine\r\na lone\rcarriage return\r\n";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function openCrlfConflict(): Promise<Mounted> {
  return openConflict(CRLF_FILE);
}

/** Opens the merge view of a conflicted file of the hostile project, with `onDisk` as its content when given. */
async function openConflict(file: string, onDisk?: string): Promise<Mounted> {
  const mounted = mountApp();
  if (onDisk !== undefined) {
    mounted.stub.projects.editOnDisk(HOSTILE_PROJECT, file, onDisk);
  }
  await settle();
  await click(mounted.root, "Projects");
  await click(mounted.root, label(HOSTILE_PROJECT).shown);
  await click(mounted.root, `resolve ${label(file).shown}`);
  return mounted;
}

/** A key pressed in the editor, as CodeMirror's keymap sees it. */
function press(view: EditorView, init: KeyboardEventInit): void {
  view.contentDOM.dispatchEvent(new KeyboardEvent("keydown", { ...init, bubbles: true, cancelable: true }));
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

describe("undo in the merge view", () => {
  it("an undone edit gives every untouched line its own ending back, a redone one the file's style", async () => {
    app = await openConflict(CRLF_FILE);
    const view = result(app.root);
    view.dispatch({ changes: { from: view.state.doc.line(2).to, insert: "!" }, userEvent: "input.type" });
    const edited = CRLF_MARKED.replace("<<<<<<< ours\n", "<<<<<<< ours!\r\n");
    expect(fileTextOf(view.state)).toBe(edited);

    expect(undo(view)).toBe(true);
    expect(fileTextOf(view.state)).toBe(CRLF_MARKED);
    expect(redo(view)).toBe(true);
    expect(fileTextOf(view.state)).toBe(edited);
    expect(undo(view)).toBe(true);
    await click(app.root, "Review the resolution");

    expect(plannedText(app)).toBe(CRLF_MARKED);
  });

  it("Ctrl+Z undoes a chunk taken with the arrow, Ctrl+Shift+Z takes it again", async () => {
    app = await openConflict(CRLF_FILE);
    const view = result(app.root);
    const start = view.state.doc.toString();
    app.root.querySelector(".cm-merge-revert button")?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    const taken = view.state.doc.toString();
    expect(taken).not.toBe(start);

    press(view, { key: "z", keyCode: 90, ctrlKey: true });
    expect(view.state.doc.toString()).toBe(start);
    expect(fileTextOf(view.state)).toBe(CRLF_MARKED);
    press(view, { key: "Z", keyCode: 90, ctrlKey: true, shiftKey: true });
    expect(view.state.doc.toString()).toBe(taken);
  });
});

describe("multi-line text inserted by the browser", () => {
  it.each([
    ["CRLF", CRLF_FILE, "one\r\ntwo\r\nthree\r\n"],
    ["LF", HOSTILE_FILE, "one\ntwo\nthree\n"],
  ])("adds exactly its lines in the file's style: %s", async (_, file, expected) => {
    app = await openConflict(file);
    const view = result(app.root);
    view.dispatch({ selection: { anchor: 0, head: view.state.doc.length } });
    const event = new InputEvent("beforeinput", {
      inputType: "insertText",
      data: "one\ntwo\nthree\n",
      bubbles: true,
      cancelable: true,
    });
    view.contentDOM.dispatchEvent(event);
    await click(app.root, "Review the resolution");

    expect(event.defaultPrevented).toBe(true);
    expect(plannedText(app)).toBe(expected);
  });
});

describe("conflict markers ending in CRLF", () => {
  it("shows each marker on its own line and sends CRLF throughout once they are removed", async () => {
    // As the core writes them from TSK-048 on: every marker line of a CRLF file ends in CRLF.
    app = await openConflict(CRLF_FILE, CRLF_MARKED.replaceAll(/(?<!\r)\n/g, "\r\n"));
    const view = result(app.root);

    expect(view.state.doc.toString().split("\n").slice(0, 7)).toEqual([
      "# Rules",
      "<<<<<<< ours",
      "mine",
      "=======",
      "theirs",
      ">>>>>>> theirs",
      "a lone\rcarriage return",
    ]);
    view.dispatch({ changes: { from: view.state.doc.line(2).from, to: view.state.doc.line(6).to, insert: "mine" } });
    await click(app.root, "Review the resolution");

    expect(plannedText(app)).toBe(RESOLVED);
  });
});
