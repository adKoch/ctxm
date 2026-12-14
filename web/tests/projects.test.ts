// The project views against the contract stub: every registered project, a project's status, its local diff and its
// incoming changes, read-only.

import { afterEach, describe, expect, it } from "vitest";
import { HOSTILE_FILE, HOSTILE_PROJECT, label, MULTI, SEVERAL } from "../stub/contract.ts";
import { click, goBack, type Mounted, mountApp, settle, texts } from "./helpers.ts";

const HOSTILE_PATH_SHOWN = label(HOSTILE_PROJECT).shown;

let app: Mounted | undefined;

afterEach(() => {
  app?.close();
  app = undefined;
});

async function openProjects(): Promise<Mounted> {
  const mounted = mountApp();
  await settle();
  await click(mounted.root, "Projects");
  return mounted;
}

function rows(root: HTMLElement): string[][] {
  return [...root.querySelectorAll(".files tbody tr")].map((row) =>
    [...row.querySelectorAll("td")].map((cell) => cell.textContent?.trim() ?? ""),
  );
}

describe("the projects view", () => {
  it("lists every project by its shown path and marks a missing one", async () => {
    app = await openProjects();

    expect(texts(app.root, ".projects li .card-header .shown")).toEqual([
      "/home/me/game",
      MULTI,
      "/home/me/old-poc",
      SEVERAL,
      HOSTILE_PATH_SHOWN,
    ]);
    expect(HOSTILE_PATH_SHOWN).toBe("/home/me/zero\\u{200b}width\\u{a0}pro\\u{202e}ject");
    expect(app.root.querySelector(".projects li.missing")?.textContent).toMatch(/old-poc\s+missing/);
    expect(app.root.textContent).not.toContain(HOSTILE_PROJECT);
  });

  it("sums each present project's file states on its card, never asking for a missing one's", async () => {
    app = await openProjects();

    const summaries = [...app.root.querySelectorAll(".projects li")].map((card) =>
      texts(card as HTMLElement, ".summary .badge"),
    );
    expect(summaries).toEqual([
      ["1 conflicted", "1 unreadable"],
      ["clean"],
      ["missing"],
      ["1 modified"],
      ["4 conflicted"],
    ]);
    const asked = app.calls.map((call) => new URL(call.url)).filter((url) => url.pathname.endsWith("/status"));
    expect(asked.map((url) => url.searchParams.get("project"))).toEqual([
      "/home/me/game",
      MULTI,
      SEVERAL,
      HOSTILE_PROJECT,
    ]);
  });

  it("shows a project's templates and every file's state, conflicted files standing out", async () => {
    app = await openProjects();
    await click(app.root, "/home/me/game");

    expect(texts(app.root, ".applied li")).toEqual([expect.stringMatching(/rust\s+\(local, commit 3f2c1a9e0b7d\)/)]);
    expect(rows(app.root)).toEqual([
      ["CLAUDE.md", "conflicted", "rust", "Resolve"],
      ["check.sh", "unreadable path `check.sh` passes through a symlink, which ctxm never follows", "rust", ""],
    ]);
    expect(app.root.querySelector(".state-conflicted .badge")?.textContent).toBe("conflicted");
    expect(app.root.querySelector(".conflict-count")?.textContent).toContain("1 conflicted file");
  });

  it("sends the raw project path back, percent-encoded", async () => {
    app = await openProjects();
    await click(app.root, HOSTILE_PATH_SHOWN);

    const status = app.calls.map((call) => new URL(call.url)).filter((url) => url.pathname.endsWith("/status"));
    expect(status.at(-1)?.searchParams.get("project")).toBe(HOSTILE_PROJECT);
    expect(texts(app.root, ".files tbody td:first-child")).toContain(label(HOSTILE_FILE).shown);
  });
});

describe("the local diff", () => {
  it("shows each file's diff lines as the contract returns them, as text", async () => {
    app = await openProjects();
    await click(app.root, "/home/me/game");
    await click(app.root, "Local diff");

    expect(texts(app.root, ".diff .line")).toEqual([
      "--- a/CLAUDE.md",
      "+++ b/CLAUDE.md",
      "@@ -1,2 +1,2 @@",
      " # Rules",
      "-Use tabs.",
      "+Use\\u{9}tabs.",
    ]);
    expect(app.root.querySelector(".diff .removed")?.textContent).toBe("-Use tabs.");
  });

  it("says a withheld file's content is withheld instead of showing a diff", async () => {
    app = await openProjects();
    await click(app.root, HOSTILE_PATH_SHOWN);
    await click(app.root, "Local diff");

    const articles = [...app.root.querySelectorAll(".file-diff")];
    expect(articles[0]?.querySelector("h3")?.textContent).toContain(".env");
    expect(articles[0]?.querySelector(".withheld")?.textContent).toContain("ctxm diff");
    expect(articles[0]?.querySelector(".diff")).toBeNull();
    expect(articles[1]?.textContent).toContain("+an RLO \\u{202e} here, a ZWSP \\u{200b} here");
  });
});

describe("incoming changes", () => {
  it("shows the update's review with its code-running marks, its diff and the command, nothing to write", async () => {
    app = await openProjects();
    await click(app.root, "/home/me/game");
    await click(app.root, "Incoming changes");

    const script = [...app.root.querySelectorAll(".reviewed tbody tr")][1];
    expect(script?.classList.contains("runs-code")).toBe(true);
    expect(script?.querySelector(".code-marks")?.textContent).toBe("!! CAN RUN CODE: executable, script");
    expect(script?.querySelector(".mark")?.textContent).toBe("EXECUTABLE");
    expect(app.root.querySelector(".conflict")?.textContent).toBe("CONFLICT");
    expect(app.root.querySelector(".code-running")?.textContent).toMatch(/1\s+change\s+can run code/);
    expect(texts(app.root, ".diff .line")).toContain("+cargo test --workspace");
    expect(app.root.querySelector(".command")?.textContent).toBe(
      "ctxm update --yes 5c1d0e2f3a4b5c6d7e8f90112233445566778899aabbccddeeff001122334455",
    );
    expect(app.root.querySelector("form, input, textarea, [contenteditable='true']")).toBeNull();
  });

  it("marks a withheld file and says where to see it", async () => {
    app = await openProjects();
    await click(app.root, HOSTILE_PATH_SHOWN);
    await click(app.root, "Incoming changes");

    expect(app.root.querySelector(".up-to-date")?.textContent).toContain("Up to date");
    expect(app.root.querySelector(".withheld-tag")?.closest("tr")?.textContent).toContain(".env");
    expect(app.root.querySelector(".withheld")?.textContent).toContain("ctxm diff --incoming");
  });
});

describe("read-only views", () => {
  it("send only GET requests", async () => {
    app = await openProjects();
    await click(app.root, "/home/me/game");
    await click(app.root, "Local diff");
    await goBack();
    await click(app.root, "Incoming changes");

    expect(app.calls.map((call) => call.init.method)).toEqual(app.calls.map(() => "GET"));
  });
});
