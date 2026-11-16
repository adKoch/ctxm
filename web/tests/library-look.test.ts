// The library side in the look of 0.2 (REQ-002 §2.2): templates as cards, a template's entries and actions, and
// hostile names on every library screen still shown as text.

import { afterEach, describe, expect, it } from "vitest";
import { ContractStub, HOSTILE, label } from "../stub/contract.ts";
import { click, heading, type Mounted, mountApp, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function card(mounted: Mounted, name: string): HTMLElement {
  const found = [...mounted.root.querySelectorAll<HTMLElement>(".templates [aria-label]")].find(
    (candidate) => candidate.getAttribute("aria-label") === `template ${name}`,
  );
  if (found === undefined) {
    throw new Error(`no card for ${name}`);
  }
  return found;
}

/** A stub whose template list says the first template cannot be read. */
function stubWithProblem(): ContractStub {
  const stub = new ContractStub();
  const answer = stub.answer.bind(stub);
  stub.answer = (request) => {
    const response = answer(request);
    if (request.url === "/api/v1/templates" && response.status === 200) {
      const [first] = (response.body as { templates: { problem: string | null }[] }).templates;
      if (first !== undefined) {
        first.problem = "template.toml: expected a table";
      }
    }
    return response;
  };
  return stub;
}

describe("the library as cards", () => {
  it("shows each template as a card with its name and description", async () => {
    app = mountApp();
    await settle();

    expect(card(app, "claude-base").textContent).toContain("Shared Claude Code rules");
    expect(card(app, "game\\u{a0}art").textContent).toContain("No description.");
    expect(texts(card(app, "game\\u{a0}art"), ".card-header .badge")).toEqual(["copy"]);
  });

  it("opens a template with one click on its card", async () => {
    app = mountApp();
    await settle();
    card(app, "claude-base").querySelector("button")?.click();
    await settle();

    expect(heading(app)).toBe("Template claude-base");
  });

  it("marks a template that cannot be read and says why", async () => {
    app = mountApp({ stub: stubWithProblem() });
    await settle();

    expect(texts(card(app, "claude-base"), ".card-header .badge")).toEqual(["problem"]);
    expect(card(app, "claude-base").querySelector(".problem")?.textContent).toBe("template.toml: expected a table");
  });
});

describe("a template's screen", () => {
  it("shows merge types and rendering as badges beside each entry", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");

    const [, fragment] = [...app.root.querySelectorAll(".items li")];
    expect(texts(fragment as HTMLElement, ".badge")).toEqual(["fragment", "markdown-merge"]);
  });

  it("offers preview and compose as the screen's actions", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "rust");
    expect(texts(app.root, ".page-header .actions button")).toEqual(["Preview flattened", "Compose a template"]);

    await click(app.root, "Compose a template");
    expect(heading(app)).toBe("Compose a template");
  });
});

describe("hostile names on the library screens", () => {
  it.each([
    ["markup", HOSTILE.markup],
    ["an RLO", HOSTILE.rlo],
  ])("shows a template named with %s as text on its screen, preview and fragment", async (_, raw) => {
    const shown = label(raw).shown;
    app = mountApp();
    await settle();
    await click(app.root, shown);
    expect(heading(app)).toBe(`Template ${shown}`);

    await click(app.root, "Preview flattened");
    expect(heading(app)).toBe(`Preview of ${shown}`);
    await click(app.root, `${shown}/CLAUDE.md`);
    expect(heading(app)).toBe(`Fragment ${shown}/CLAUDE.md`);
    expect(app.root.querySelector("script, [onerror]")).toBeNull();
    expect(app.root.textContent).not.toContain(HOSTILE.rlo);
  });
});
