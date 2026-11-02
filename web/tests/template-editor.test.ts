// The template editor (REQ-004 §2.1–2.3): a template written from scratch, a local one changed, code marks before the
// save, refusals that keep the work, keys typed in it. Against the contract stub.

import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import type { AuthorRequest, TemplateList } from "../src/lib/api/types.ts";
import { CHECK_PAUSE_MS } from "../src/lib/template-editor/draft-check.ts";
import { HOSTILE } from "../stub/contract.ts";
import { HOSTILE_MARKDOWN } from "../stub/examples.ts";
import { click, heading, type Mounted, mountApp, openAddress, settle, TOKEN } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function field<T extends HTMLElement>(mounted: Mounted, label: string): T {
  const found = mounted.root.querySelector<T>(`:is(input, select)[aria-label="${label}"], input[name="${label}"]`);
  if (found === null) {
    throw new Error(`no field ${label}`);
  }
  return found;
}

/** Types into a field or picks a choice, as the user would: an `input`, then a `change`. */
async function type(mounted: Mounted, label: string, value: string): Promise<void> {
  const input = field<HTMLInputElement>(mounted, label);
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  input.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

function editor(mounted: Mounted, card: string): EditorView {
  const found = mounted.root.querySelector(`[aria-label="${card}"] .cm-editor`);
  const view = found === null ? null : EditorView.findFromDOM(found as HTMLElement);
  if (view === null) {
    throw new Error(`no editor in ${card}`);
  }
  return view;
}

async function write(mounted: Mounted, card: string, text: string): Promise<void> {
  const view = editor(mounted, card);
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
  await settle();
}

/** Waits past the pause after the last change, so the draft's check has answered. */
async function checked(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, CHECK_PAUSE_MS + 20));
  await settle();
}

/** The one save sent to `path`. */
function sentOnce(mounted: Mounted, path: string): AuthorRequest {
  const bodies = mounted.calls.filter((call) => call.url.endsWith(path)).map((call) => String(call.init.body));
  expect(bodies).toHaveLength(1);
  return JSON.parse(bodies[0] as string);
}

function marks(mounted: Mounted, card: string): string {
  return mounted.root.querySelector(`[aria-label="${card}"] .code-marks`)?.textContent ?? "";
}

/** Saves a description straight to the stub, as another page or the CLI would: the library moves on. */
function changeElsewhere(mounted: Mounted): void {
  const asked = { authorization: `Bearer ${TOKEN}`, contentType: "application/json" };
  const list = mounted.stub.answer({ ...asked, method: "GET", url: "/api/v1/templates", body: null }).body;
  const body = JSON.stringify({ name: "rust", readAt: (list as TemplateList).commit, description: "elsewhere" });
  const answer = mounted.stub.answer({ ...asked, method: "POST", url: "/api/v1/templates/description", body });
  expect(answer.status).toBe(200);
}

async function newTemplate(name: string): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "New template");
  await type(mounted, "name", name);
  return mounted;
}

describe("a new template", () => {
  it("is stored as one commit with its files and opens on its screen", async () => {
    app = await newTemplate("base");
    await write(app, "description", "# Base");
    for (const [index, target] of ["CLAUDE.md", "docs/notes.txt"].entries()) {
      const number = index + 1;
      await click(app.root, "Add a file");
      await type(app, `target of file ${number}`, target);
      await write(app, `file ${number}`, `content ${number}\r\n`);
    }
    await type(app, "merge type of file 1", "markdown-merge");
    await click(app.root, "Save");

    const stored = sentOnce(app, "/templates/new");
    expect(stored.description).toBe("# Base");
    const written = stored.entries.map(
      (entry) => entry.kind === "written" && [entry.path, entry.mergeType, entry.content.text],
    );
    expect(written).toEqual([
      ["CLAUDE.md", "markdown-merge", "content 1\r\n"],
      ["docs/notes.txt", null, "content 2\r\n"],
    ]);
    expect(heading(app)).toBe("Template base");
    expect(window.location.hash).toBe("#/template/base");
    await click(app.root, "Compose");
    expect(app.root.querySelector('[aria-label="add base"]')).not.toBeNull();
  });

  it("marks a file whose target can run code, with the reason, before the save", async () => {
    app = await newTemplate("base");
    await click(app.root, "Add a file");
    await type(app, "target of file 1", ".envrc");
    await checked();

    expect(marks(app, "file 1")).toBe("!! CAN RUN CODE: envrc");
    expect(app.calls.some((call) => call.url.endsWith("/templates/new"))).toBe(false);
  });

  it("refuses a bad name with its reason and keeps everything typed", async () => {
    app = await newTemplate("../up");
    await click(app.root, "Add a file");
    await type(app, "target of file 1", "a.txt");
    await write(app, "file 1", "kept text");
    await click(app.root, "Save");

    expect(app.root.querySelector('[role="alert"] .word')?.textContent).toBe("invalid-name");
    expect(field<HTMLInputElement>(app, "target of file 1").value).toBe("a.txt");
    expect(editor(app, "file 1").state.doc.toString()).toBe("kept text");
  });

  it("says before the save that a bad target would be refused, and why", async () => {
    app = await newTemplate("base");
    await click(app.root, "Add a file");
    await type(app, "target of file 1", "../outside");
    await checked();

    expect(app.root.querySelector('[role="status"] strong')?.textContent).toBe("library-error");
  });
});

describe("editing a local template", () => {
  it("stores one commit of changed files (one kept outside its folder), an added and a removed one", async () => {
    app = await openAddress("#/template/claude-base");
    await click(app.root, "Edit template");
    expect(window.location.hash).toBe("#/template/claude-base/edit");
    await write(app, "file 1", "changed");
    await type(app, "target of file 1", "AGENTS.md");
    await click(app.root, "remove file 2");
    await write(app, "file 2", "#!/bin/sh\necho changed\n");
    await click(app.root, "Add a file");
    await type(app, "target of file 4", "notes.md");
    await click(app.root, "Save");

    const stored = sentOnce(app, "/templates/edit");
    expect(stored.entries.map((entry) => [entry.kind, "target" in entry ? entry.target : ""])).toEqual([
      ["written", "AGENTS.md"],
      ["written", ".claude/hooks/check.sh"],
      ["kept", ".claude/skills/review"],
      ["written", "notes.md"],
    ]);
    expect(heading(app)).toBe("Template claude-base");
    expect(app.root.textContent).toContain("AGENTS.md");
  });

  it("refuses a save after the library changed, and keeps the edit", async () => {
    app = await openAddress("#/template/claude-base/edit");
    await write(app, "file 1", "my edit");
    changeElsewhere(app);
    await click(app.root, "Save");

    expect(app.root.querySelector('[role="alert"] .word')?.textContent).toBe("library-changed");
    expect(editor(app, "file 1").state.doc.toString()).toBe("my edit");
  });

  it("shows the marks the read found, and fires no shortcut for keys typed in a field or the editor", async () => {
    app = await openAddress("#/template/claude-base/edit");
    expect(marks(app, "file 3")).toBe("!! CAN RUN CODE: executable, script");
    for (const target of [field(app, "target of file 1"), app.root.querySelector(".cm-content") as HTMLElement]) {
      target.dispatchEvent(new KeyboardEvent("keydown", { key: "l", bubbles: true }));
      await settle();
    }

    expect(heading(app)).toBe("Edit template claude-base");
  });

  it("shows a hostile name as text and a hostile Markdown file's Preview with nothing live", async () => {
    app = await openAddress(`#/template/${encodeURIComponent(HOSTILE.markup)}/edit`);
    expect(app.root.querySelector("h2 img, h2 [onerror]")).toBeNull();
    await type(app, "target of file 1", "x.md");
    await write(app, "file 1", HOSTILE_MARKDOWN);
    await click(app.root.querySelector('[aria-label="file 1"]') as HTMLElement, "Preview");

    const preview = app.root.querySelector('[aria-label="preview of file 1"]') as HTMLElement;
    expect(preview.querySelector("script, img, [onerror], [onclick], [style]")).toBeNull();
  });
});
