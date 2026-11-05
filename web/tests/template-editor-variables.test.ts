// The template editor's variables (REQ-004 §3.2): added, changed and removed, saved with the template; a name the
// save would refuse says why, keeps what was typed and sends nothing. Against the contract stub.

import { afterEach, describe, expect, it } from "vitest";
import type { AuthorRequest } from "../src/lib/api/types.ts";
import { click, heading, type Mounted, mountApp, settle } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function field(mounted: Mounted, label: string): HTMLInputElement | HTMLTextAreaElement {
  const found = mounted.root.querySelector<HTMLInputElement>(
    `:is(input, textarea)[aria-label="${label}"], input[name="${label}"]`,
  );
  if (found === null) {
    throw new Error(`no field ${label}`);
  }
  return found;
}

/** Types into a field as the user would. */
async function type(mounted: Mounted, label: string, value: string): Promise<void> {
  const input = field(mounted, label);
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
  await settle();
}

/** Adds a variable, the next one in the list, with its name and default. */
async function addVariable(mounted: Mounted, number: number, name: string, value: string): Promise<void> {
  await click(mounted.root, "Add a variable");
  await type(mounted, `name of variable ${number}`, name);
  await type(mounted, `default of variable ${number}`, value);
}

function savesTo(mounted: Mounted, path: string): AuthorRequest[] {
  const bodies = mounted.calls.filter((call) => call.url.endsWith(path)).map((call) => String(call.init.body));
  return bodies.map((body) => JSON.parse(body));
}

function shownVariables(mounted: Mounted): string[][] {
  const rows = [...mounted.root.querySelectorAll('[aria-label="variables"] .variable')];
  return rows.map((row) =>
    [...row.querySelectorAll("input, textarea")].map((input) => (input as HTMLInputElement).value),
  );
}

/** A new template `vars` with the variables `kept`, `changed` and `removed`, saved and opened. */
async function savedWithThree(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "New template");
  await type(mounted, "name", "vars");
  for (const [index, name] of ["kept", "changed", "removed"].entries()) {
    await addVariable(mounted, index + 1, name, `${name} value`);
  }
  await click(mounted.root, "Save");
  return mounted;
}

describe("a template's variables", () => {
  it("are saved as added, changed and removed, and read back so", async () => {
    app = await savedWithThree();
    expect(heading(app)).toBe("Template vars");
    await click(app.root, "Edit template");
    // Read back in name order: changed, kept, removed.
    await type(app, "default of variable 1", "two\nlines");
    await click(app.root, "remove variable 3");
    await addVariable(app, 3, "added", "new value");
    await click(app.root, "Save");

    expect(savesTo(app, "/templates/edit")[0]?.variables).toEqual([
      { name: "changed", value: "two\nlines" },
      { name: "kept", value: "kept value" },
      { name: "added", value: "new value" },
    ]);
    await click(app.root, "Edit template");
    expect(shownVariables(app)).toEqual([
      ["added", "new value"],
      ["changed", "two\nlines"],
      ["kept", "kept value"],
    ]);
  });

  it.each([
    ["1st", "letters, digits and `_`"],
    ["project", "reserved for a built-in"],
    ["same", "given twice"],
  ])("refuses the name %s with its reason, keeps it and sends nothing", async (name, reason) => {
    app = mountApp();
    await settle();
    await click(app.root, "New template");
    await type(app, "name", "vars");
    await addVariable(app, 1, "same", "first");
    await addVariable(app, 2, name, "typed");
    await click(app.root, "Save");

    expect(app.root.querySelector('[role="alert"] .word')?.textContent).toBe("invalid-variable");
    expect(app.root.querySelector('[role="alert"] .message')?.textContent).toContain(reason);
    expect(app.root.querySelector('[aria-label="variables"] .problem')?.textContent).toContain(reason);
    expect(field(app, "name of variable 2").value).toBe(name);
    expect(field(app, "default of variable 2").value).toBe("typed");
    expect(savesTo(app, "/templates/new")).toEqual([]);
  });

  it.each([
    ["a right-to-left override", `invoice${String.fromCodePoint(0x202e)}exe`, "invoice\\u{202e}exe"],
    ["a zero-width space", `zero${String.fromCodePoint(0x200b)}width`, "zero\\u{200b}width"],
    ["a control character", "bell\u0007", "bell\\u{7}"],
  ])("names a refused name with %s escaped, in the field and the refusal", async (_, name, shown) => {
    app = mountApp();
    await settle();
    await click(app.root, "New template");
    await type(app, "name", "vars");
    await addVariable(app, 1, name, "typed");
    await click(app.root, "Save");

    const reason = "a variable name is letters, digits and `_`, not starting with a digit";
    expect(app.root.querySelector('[role="alert"] .message')?.textContent).toBe(
      `variable 1 (\`${shown}\`): ${reason}; nothing was written`,
    );
    expect(app.root.querySelector('[aria-label="variables"] .problem')?.textContent).toBe(`\`${shown}\`: ${reason}`);
    expect(field(app, "name of variable 1").value).toBe(name);
    expect(savesTo(app, "/templates/new")).toEqual([]);
  });
});
