// Multi-instance templates and structured presets across Projects, Project, Incoming and Draft screens (REQ-014,
// behaviour `apply-multiple-instances` and `apply-with-presets`).

import { afterEach, describe, expect, it } from "vitest";
import type { DraftPreview } from "../src/lib/api/draft-types.ts";
import { ContractStub, label, MULTI } from "../stub/contract.ts";
import { click, heading, type Mounted, mountApp, openAddress, reloadApp, settle, texts } from "./helpers.ts";

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

function oneSpaced(text: string): string {
  return text.replace(/\s+/g, " ").trim();
}

function multiDraft(): DraftPreview {
  return {
    project: label(MULTI),
    templates: [label("agent(claude)"), label("agent(codex)")],
    instances: [
      { template: label("agent"), presets: [label("claude")], label: label("agent(claude)") },
      { template: label("agent"), presets: [label("codex")], label: label("agent(codex)") },
    ],
    own: [],
    draftCommit: "3f2c1a9e0b7d8e1a2b3c4d5e6f708192a3b4c5d6",
    commit: "3f2c1a9e0b7d8e1a2b3c4d5e6f708192a3b4c5d6",
    libraryChanged: false,
    changedTemplates: [],
    planId: "2".repeat(64),
    files: [],
    clashes: { state: "read", groups: [] },
  };
}

async function openMultiDraft(): Promise<Mounted> {
  const stub = new ContractStub();
  const answer = stub.answer.bind(stub);
  stub.answer = (request) =>
    request.url.startsWith(`/api/v1/projects/draft?project=${encodeURIComponent(MULTI)}`)
      ? { status: 200, body: multiDraft() }
      : answer(request);
  window.history.replaceState(null, "", `/#/project/${encodeURIComponent(MULTI)}/draft`);
  const mounted = reloadApp({ stub });
  await settle();
  return mounted;
}

describe("multi-instance templates and presets on project screens", () => {
  // catches: ProjectsScreen collapsing or dropping canonical instance labels (`agent(claude)`, `agent(codex)`).
  it("shows both canonical instance labels on the Projects card", async () => {
    app = mountApp();
    await settle();
    await click(app.root, "Projects");

    const card = app.root.querySelector(`[aria-label="project ${MULTI}"]`);
    expect(card).not.toBeNull();
    expect(texts(card as HTMLElement, ".templates .tag .shown")).toEqual(["agent(claude)", "agent(codex)"]);
  });

  // catches: ProjectScreen keying applied templates by bare `name.raw` (crashing on two instances of `agent`) or
  // omitting canonical `label` and structured `presets`.
  it("lists both applied instances without key collision and shows their structured presets on ProjectScreen", async () => {
    app = await openAddress(`#/project/${encodeURIComponent(MULTI)}`);

    expect(heading(app)).toBe(`Project ${MULTI}`);
    const applied = texts(app.root, ".applied li").map(oneSpaced);
    expect(applied).toHaveLength(2);
    expect(applied[0]).toContain("agent(claude)");
    expect(applied[0]).toContain("preset: claude");
    expect(applied[1]).toContain("agent(codex)");
    expect(applied[1]).toContain("preset: codex");

    const writers = texts(app.root, ".files tbody .template").map(oneSpaced);
    expect(writers).toContain("agent(claude)");
    expect(writers).toContain("agent(codex)");
  });

  // catches: IncomingScreen dropping canonical instance labels or structured presets on multi-instance plans.
  it("shows both canonical instance labels and structured presets on IncomingScreen", async () => {
    app = await openAddress(`#/project/${encodeURIComponent(MULTI)}/incoming`);

    expect(heading(app)).toBe(`Incoming changes for ${MULTI}`);
    expect(oneSpaced(app.root.querySelector(".written-by")?.textContent ?? "")).toBe("agent(claude), agent(codex)");
    const instances = texts(app.root, ".instances li").map(oneSpaced);
    expect(instances).toEqual(["agent(claude) preset: claude", "agent(codex) preset: codex"]);
  });

  // catches: DraftSetup keying drafted templates by bare template name or omitting structured presets.
  it("shows both canonical instance labels and structured presets on DraftScreen", async () => {
    app = await openMultiDraft();

    expect(heading(app)).toBe(`Draft for ${MULTI}`);
    const items = texts(app.root, ".templates li").map(oneSpaced);
    expect(items).toEqual(["agent(claude) preset: claude", "agent(codex) preset: codex"]);
  });
});
