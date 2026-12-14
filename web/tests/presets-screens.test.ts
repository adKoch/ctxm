// Template screen available presets and Preview screen preset selector + unrendered target markers (REQ-014,
// behaviours `apply-with-presets` and `choose-template-version`).

import { afterEach, describe, expect, it } from "vitest";
import { addressOf, routeAt } from "../src/lib/routes.ts";
import { click, type Mounted, openAddress, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function checkbox(mounted: Mounted, preset: string): HTMLInputElement {
  const input = mounted.root.querySelector<HTMLInputElement>(`input[type="checkbox"][data-preset="${preset}"]`);
  if (input === null) {
    throw new Error(`no checkbox for preset ${preset}`);
  }
  return input;
}

async function togglePreset(mounted: Mounted, preset: string): Promise<void> {
  const input = checkbox(mounted, preset);
  input.checked = !input.checked;
  input.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

function oneSpaced(text: string): string {
  return text.replace(/\s+/g, " ").trim();
}

function targetRows(mounted: Mounted): { target: string; unrendered: boolean }[] {
  return [...mounted.root.querySelectorAll(".entries tbody tr")].map((row) => ({
    target: row.querySelector(".target-cell .shown")?.textContent?.trim() ?? "",
    unrendered: row.querySelector(".target-cell .badge")?.textContent?.trim() === "unrendered target",
  }));
}

describe("TemplateScreen available presets", () => {
  // catches: TemplateScreen omitting available presets (name, source, description, variables) on format-2 templates.
  it("lists available presets with name, source, description and variables on a format-2 template", async () => {
    app = await openAddress("#/template/agent");

    expect(texts(app.root, ".presets .preset-name")).toEqual(["claude", "strict"]);
    expect(texts(app.root, ".presets .badge")).toEqual(["library", "template"]);
    expect(texts(app.root, ".presets .preset-description").join(" ")).toContain("Claude");
    expect(texts(app.root, ".presets .preset-variables dt")).toContain("agent_file");
    expect(texts(app.root, ".presets .preset-variables dd")).toContain("CLAUDE.md");
  });

  // catches: TemplateScreen rendering an empty Presets card on templates without presets.
  it("omits the Presets card on a template without presets", async () => {
    app = await openAddress("#/template/rust");
    expect(app.root.querySelector(".presets")).toBeNull();
  });
});

describe("PreviewScreen preset selector and unrendered markers", () => {
  // catches: PreviewScreen missing the preset selector, failing to pass preset= to previewTemplate, losing focus,
  // or hiding the non-colour-only unrendered target badge.
  it("selects and combines presets in order, updates rendered targets, marks unrendered targets and keeps focus", async () => {
    app = await openAddress("#/template/agent/preview");

    expect(texts(app.root, ".preset-option .preset-name")).toEqual(["claude", "strict"]);
    expect(targetRows(app)).toEqual([{ target: "AGENTS.md", unrendered: false }]);

    await togglePreset(app, "claude");
    expect(window.location.hash).toBe("#/template/agent/preview/presets/claude");
    expect(document.activeElement).toBe(checkbox(app, "claude"));
    expect(targetRows(app)).toEqual([
      { target: "CLAUDE.md", unrendered: false },
      { target: "{{ project.name }}-notes.md", unrendered: true },
    ]);
    expect(oneSpaced(app.root.querySelector(".order-list")?.textContent ?? "")).toBe("claude");

    await togglePreset(app, "strict");
    expect(window.location.hash).toBe("#/template/agent/preview/presets/claude%2Cstrict");
    expect(document.activeElement).toBe(checkbox(app, "strict"));
    expect(oneSpaced(app.root.querySelector(".order-list")?.textContent ?? "")).toBe("claude, strict");

    await click(app.root, "Clear presets");
    expect(window.location.hash).toBe("#/template/agent/preview");
    expect(checkbox(app, "claude").checked).toBe(false);
    expect(checkbox(app, "strict").checked).toBe(false);
    expect(document.activeElement).toBe(checkbox(app, "claude"));
  });

  // catches: preview preset addresses failing to round-trip through routes.ts or failing on direct navigation / Back.
  it("round-trips preview preset routes and restores presets on direct address and Back", async () => {
    const route = { kind: "preview" as const, name: "agent", presets: ["claude", "strict"] };
    expect(routeAt(addressOf(route))).toEqual(route);
    expect(routeAt("#/template/agent/preview/presets")).toBeNull();

    app = await openAddress("#/template/agent/preview/presets/claude,strict");
    expect(checkbox(app, "claude").checked).toBe(true);
    expect(checkbox(app, "strict").checked).toBe(true);
    expect(oneSpaced(app.root.querySelector(".order-list")?.textContent ?? "")).toBe("claude, strict");

    await togglePreset(app, "strict");
    expect(window.location.hash).toBe("#/template/agent/preview/presets/claude");
    expect(checkbox(app, "strict").checked).toBe(false);

    window.history.back();
    await settle();
    expect(window.location.hash).toBe("#/template/agent/preview/presets/claude%2Cstrict");
    expect(checkbox(app, "claude").checked).toBe(true);
    expect(checkbox(app, "strict").checked).toBe(true);
    expect(oneSpaced(app.root.querySelector(".order-list")?.textContent ?? "")).toBe("claude, strict");
  });

  // catches: duplicate or empty presets in the preview address crashing PresetSelector with duplicate keys instead of
  // showing the server's 400 bad-request refusal.
  it("shows bad-request without crashing when the preview address has duplicate or empty presets", async () => {
    for (const bad of ["#/template/agent/preview/presets/claude,claude", "#/template/agent/preview/presets/,"]) {
      app?.close();
      app = await openAddress(bad);
      expect(app.root.querySelector('[role="alert"]')?.textContent, bad).toContain("bad-request");
    }
  });

  // catches: an unknown preset in the address crashing PreviewScreen instead of showing the server's refusal.
  it("shows the server refusal when the preview address names an unknown preset", async () => {
    app = await openAddress("#/template/agent/preview/presets/missing");
    expect(app.root.querySelector('[role="alert"]')?.textContent).toContain("library-error");
  });
});
