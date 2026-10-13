// A reviewed resolution the server refuses at confirmation: the refusal by its word, nothing else sent, and a new
// review before anything can be confirmed again.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { GAME, label } from "../stub/contract.ts";
import { button, click, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** Opens CLAUDE.md of the game project, writes a resolution and reviews it. */
async function reviewResolution(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Projects");
  await click(mounted.root, GAME);
  await click(mounted.root, "resolve CLAUDE.md");
  const editor = mounted.root.querySelector<HTMLElement>(".cm-merge-a");
  const view = editor === null ? null : EditorView.findFromDOM(editor);
  view?.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: "# Rules\nUse tabs.\n" } });
  await click(mounted.root, "Review the resolution");
  return mounted;
}

function resolveCalls(mounted: Mounted) {
  return mounted.calls.filter((call) => new URL(call.url).pathname === "/api/v1/projects/resolution");
}

function alertWord(root: HTMLElement): string | undefined {
  return root.querySelector('[role="alert"] .word')?.textContent ?? undefined;
}

describe("a resolution that can no longer be applied", () => {
  it("shows plan-changed when the file changed since the review, and asks for a new review", async () => {
    app = await reviewResolution();
    app.stub.projects.editOnDisk(GAME, "CLAUDE.md", "# Rules\nedited elsewhere\n");
    await click(app.root, "Confirm and resolve");

    expect(alertWord(app.root)).toBe("plan-changed");
    expect(resolveCalls(app)).toHaveLength(1);
    expect(() => button(app?.root as HTMLElement, "Confirm and resolve")).toThrow();

    await click(app.root, "Review again");
    expect(app.root.querySelector('[role="alert"]')).toBeNull();
    await click(app.root, "Confirm and resolve");
    expect(resolveCalls(app)).toHaveLength(2);
    expect(app.root.querySelector('[role="status"]')?.textContent).toContain("Resolved");
  });

  it("shows any other refusal by name and writes nothing else", async () => {
    app = await reviewResolution();
    app.stub.projects.failNextWrite({
      status: 500,
      body: { error: "write-failed", message: "cannot write `CLAUDE.md`", cli: { code: 1, meaning: "error" } },
    });
    await click(app.root, "Confirm and resolve");

    expect(alertWord(app.root)).toBe("write-failed");
    expect(app.root.querySelector('[role="alert"] .message')?.textContent).toBe("cannot write `CLAUDE.md`");
    expect(resolveCalls(app)).toHaveLength(1);
    expect(button(app.root, "Review again")).toBeDefined();
  });

  it("keeps the status conflicted after a refusal", async () => {
    app = await reviewResolution();
    app.stub.projects.editOnDisk(GAME, "CLAUDE.md", "changed\n");
    await click(app.root, "Confirm and resolve");
    await click(app.root, "Back");

    expect(app.root.querySelector(".state-conflicted")?.textContent).toContain(label("CLAUDE.md").shown);
  });
});
