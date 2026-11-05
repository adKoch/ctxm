// The template editor's refusals at a narrow window (DEF-005, REQ-004 §4): the check's note and a save's ErrorBox show
// an error's text through ErrorBox's one `errorText`, whose message wraps a long unbroken name anywhere. Happy-dom
// lays nothing out, so the rule is read from ErrorBox's compiled style and the note is checked to carry it.

import { compile } from "svelte/compiler";
import { afterEach, describe, expect, it } from "vitest";
import errorBoxSource from "../src/lib/ErrorBox.svelte?raw";
import { CHECK_PAUSE_MS } from "../src/lib/template-editor/draft-check.ts";
import { click, type Mounted, mountApp, settle } from "./helpers.ts";

const WIDE_NAME = `wide-${"L".repeat(70)}`;
const BAD_VARIABLE = `bad-name${"x".repeat(60)}`;

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

/** The style ErrorBox gives an error's message, as compiled. */
function messageStyle(): string {
  const css = compile(errorBoxSource, { filename: "ErrorBox.svelte" }).css?.code ?? "";
  return css.match(/\.message\.svelte-[\w-]+\s*\{([^}]*)\}/)?.[1] ?? "";
}

async function type(mounted: Mounted, selector: string, value: string): Promise<void> {
  const input = mounted.root.querySelector<HTMLInputElement>(selector);
  if (input === null) {
    throw new Error(`no field ${selector}`);
  }
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

async function refusedDraft(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "New template");
  await type(mounted, 'input[name="name"]', WIDE_NAME);
  await click(mounted.root, "Add a variable");
  await type(mounted, 'input[aria-label="name of variable 1"]', BAD_VARIABLE);
  await new Promise((resolve) => setTimeout(resolve, CHECK_PAUSE_MS + 20));
  await settle();
  return mounted;
}

function scopeOf(element: Element | null | undefined): string {
  return [...(element?.classList ?? [])].filter((name) => name.startsWith("svelte-")).join(" ");
}

describe("an error's message at a narrow window", () => {
  it("keeps every space and breaks a long unbroken name anywhere", () => {
    const style = messageStyle();
    expect(style).toMatch(/white-space:\s*pre-wrap/);
    expect(style).toMatch(/overflow-wrap:\s*anywhere/);
  });

  it("is shown the same way in the check's note and in a refused save's box", async () => {
    app = await refusedDraft();
    const note = app.root.querySelector('[role="status"] .message');
    expect(note?.textContent).toContain(WIDE_NAME);
    await click(app.root, "Save");
    const box = app.root.querySelector('[role="alert"] .message');

    expect(box?.textContent).toContain(BAD_VARIABLE);
    expect(scopeOf(note)).not.toBe("");
    expect(scopeOf(note)).toBe(scopeOf(box));
  });
});
