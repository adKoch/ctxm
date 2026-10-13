// Resolving a conflicted file in the merge view against the contract stub: planResolution with the edited content,
// its review, resolveConflict only after the user confirms it, and the refusals.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { GAME, HOSTILE_FILE, HOSTILE_PROJECT, label } from "../stub/contract.ts";
import { click, type Mounted, mountApp, settle, texts } from "./helpers.ts";

const RESOLVED = "# Rules\nUse tabs.\n";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** Opens the merge view of a conflicted file from the project's status. */
async function openConflict(project: string, file: string, nonce?: string): Promise<Mounted> {
  const mounted = mountApp({ nonce });
  await settle();
  await click(mounted.root, "Projects");
  await click(mounted.root, label(project).shown);
  await click(mounted.root, `resolve ${label(file).shown}`);
  return mounted;
}

/** The result's editor (the merge view's left side); edits go through it as the user's typing would. */
function result(root: HTMLElement): EditorView {
  const editor = root.querySelector<HTMLElement>(".cm-merge-a");
  const view = editor === null ? null : EditorView.findFromDOM(editor);
  if (view === null) {
    throw new Error("no merge view");
  }
  return view;
}

function edit(root: HTMLElement, text: string): void {
  const view = result(root);
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
}

function callsTo(mounted: Mounted, path: string) {
  return mounted.calls.filter((call) => new URL(call.url).pathname === `/api/v1/projects/${path}`);
}

function bodyOf(call: { init: RequestInit } | undefined): unknown {
  return JSON.parse(String(call?.init.body));
}

describe("resolving a conflict in the merge view", () => {
  it("shows the file with its markers against the template's side", async () => {
    app = await openConflict(GAME, "CLAUDE.md");

    expect(result(app.root).state.doc.toString()).toContain("<<<<<<< ours");
    expect(app.root.querySelector(".cm-merge-b .cm-content")?.getAttribute("contenteditable")).toBe("false");
    expect(app.root.querySelector(".cm-merge-b")?.textContent).toContain("Use 4 spaces.");
    expect(app.root.textContent).toContain("The first conflict marker is on line 2");
  });

  it("plans with the edited content, sends resolveConflict only after the review is confirmed", async () => {
    app = await openConflict(GAME, "CLAUDE.md");
    edit(app.root, RESOLVED);
    await click(app.root, "Review the resolution");

    expect(bodyOf(callsTo(app, "resolution/plan")[0])).toEqual({
      project: GAME,
      file: "CLAUDE.md",
      content: { encoding: "utf-8", text: RESOLVED },
    });
    expect(callsTo(app, "resolution")).toEqual([]);
    expect(app.root.querySelector(".review .change")?.textContent).toBe("modify");
    expect(texts(app.root, ".review .diff .line")).toContain("-<<<<<<< ours");

    await click(app.root, "Confirm and resolve");
    const sent = bodyOf(callsTo(app, "resolution")[0]) as Record<string, unknown>;
    expect(sent).toMatchObject({ project: GAME, file: "CLAUDE.md", content: { encoding: "utf-8", text: RESOLVED } });
    expect(sent.planId).toMatch(/^[0-9a-f]{64}$/);
  });

  it("shows the project's status afterwards, the file no longer conflicted", async () => {
    app = await openConflict(GAME, "CLAUDE.md");
    edit(app.root, RESOLVED);
    await click(app.root, "Review the resolution");
    await click(app.root, "Confirm and resolve");

    expect(app.root.querySelector('[role="status"]')?.textContent).toMatch(/Resolved\s+CLAUDE\.md;\s+0\s+conflicts/);
    expect(app.root.querySelector(".files tbody tr")?.textContent).toMatch(/CLAUDE\.md\s*modified/);
    expect(app.root.querySelector(".state-conflicted")).toBeNull();
  });

  it("refuses a result with a marker left, by the server's word, and keeps editing", async () => {
    app = await openConflict(GAME, "CLAUDE.md");
    await click(app.root, "Review the resolution");

    expect(app.root.querySelector('[role="alert"] .word')?.textContent).toBe("markers-left");
    expect(result(app.root).state.doc.toString()).toContain("<<<<<<< ours");
    expect(callsTo(app, "resolution")).toEqual([]);
  });

  it("marks a written script prominently in the review of a deleted file written again", async () => {
    app = await openConflict(HOSTILE_PROJECT, "check.sh");
    expect(result(app.root).state.doc.toString()).toBe("#!/bin/sh\ncargo test --workspace\n");
    await click(app.root, "Review the resolution");

    expect(app.root.querySelector(".review .change")?.textContent).toBe("create");
    expect(app.root.querySelector(".review .mark")?.textContent).toBe("EXECUTABLE");
    expect(app.root.querySelector(".review .code-marks")?.textContent).toBe("!! CAN RUN CODE: executable, script");
    expect(texts(app.root, ".review .diff .line")[0]).toBe("--- /dev/null");
  });

  it("resolves a deleted file kept deleted without content", async () => {
    app = await openConflict(HOSTILE_PROJECT, "check.sh");
    await click(app.root, "Review keeping it deleted");
    expect(app.root.querySelector(".review .change")?.textContent).toBe("unchanged");
    await click(app.root, "Confirm and resolve");

    expect(bodyOf(callsTo(app, "resolution")[0])).not.toHaveProperty("content");
    expect(texts(app.root, ".files tbody tr")).toContainEqual(expect.stringMatching(/^check\.sh\s*missing/));
  });
});

describe("hostile names and content in the merge view", () => {
  it("shows hidden characters as \\u{X} and gives every editor the page's nonce", async () => {
    app = await openConflict(HOSTILE_PROJECT, HOSTILE_FILE, "n0nce");

    expect(app.root.querySelector("h2")?.textContent).toContain("notes\\u{202e}dm.txt");
    expect(texts(app.root, ".cm-merge-a .cm-ctxm-hidden")).toEqual(["\\u{202e}", "\\u{200b}", "\\u{0}"]);
    const styles = [...document.querySelectorAll("style")].filter((style) => style.textContent?.includes("cm-merge"));
    expect(styles.length).toBeGreaterThan(0);
    expect(styles.map((style) => style.getAttribute("nonce"))).toEqual(styles.map(() => "n0nce"));
    expect(app.root.querySelector("script, [onerror]")).toBeNull();
  });

  it("says a denylisted file is resolved outside the UI", async () => {
    app = await openConflict(HOSTILE_PROJECT, ".env");

    expect(app.root.querySelector('[role="alert"] .word')?.textContent).toBe("denied-path");
    expect(app.root.querySelector(".withheld")).not.toBeNull();
    expect(app.root.querySelector(".cm-editor")).toBeNull();
  });
});
