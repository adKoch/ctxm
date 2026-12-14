// File states on the project screens: each project's card sums its files' states, and a project's status shows every
// state as its badge, conflicted files first, with Resolve as the action of a conflicted file only.

import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import { ApiClient } from "../src/lib/api/client.ts";
import type { FileState, FileStatus, ProjectList, ProjectStatus } from "../src/lib/api/types.ts";
import type { Screen, ScreenContext } from "../src/lib/navigation.ts";
import ProjectScreen from "../src/views/ProjectScreen.svelte";
import ProjectsScreen from "../src/views/ProjectsScreen.svelte";
import { label } from "../stub/contract.ts";
import { button, ORIGIN, settle, TOKEN, texts } from "./helpers.ts";

const EVERY_STATE: FileState[] = ["unchanged", "modified", "conflicted", "missing", "unreadable"];

/** The answers of a server holding the given projects, each with its status. */
type Answers = Map<string, ProjectStatus>;

interface Shown {
  root: HTMLElement;
  opened: Screen[];
  close: () => void;
}

let shown: Shown | undefined;

afterEach(() => {
  shown?.close();
  shown = undefined;
});

function statusOf(project: string, states: FileState[]): ProjectStatus {
  const files: FileStatus[] = states.map((state) => ({
    path: label(`${state}.md`),
    state,
    template: label("rust"),
    templates: [label("rust")],
    own: false,
    reason: state === "unreadable" ? "not UTF-8" : null,
  }));
  const conflictedFiles = states.filter((state) => state === "conflicted").length;
  const templates = [
    { name: label("rust"), presets: [], label: label("rust"), source: "local", commit: "0".repeat(40) },
  ];
  return { project: label(project), templates, files, conflictedFiles, cli: { code: 0, meaning: "success" } };
}

/** A client whose server answers listProjects with every project of `answers` and getProjectStatus from it. */
function clientOf(answers: Answers): ApiClient {
  const list: ProjectList = {
    projects: [...answers.keys()].map((path) => ({
      path: label(path),
      templates: [label("rust")],
      presence: "present",
    })),
  };
  return new ApiClient({
    token: TOKEN,
    origin: ORIGIN,
    fetch: async (url) => {
      const asked = new URL(url);
      const project = asked.searchParams.get("project") ?? "";
      const body = asked.pathname.endsWith("/status") ? answers.get(project) : list;
      return new Response(JSON.stringify(body), { status: 200, headers: { "Content-Type": "application/json" } });
    },
  });
}

/** Mounts a screen the way `App` does, against `answers`; screens it opens are recorded. */
async function show(answers: Answers, mountScreen: (target: HTMLElement, context: ScreenContext) => object) {
  const opened: Screen[] = [];
  const context: ScreenContext = {
    api: clientOf(answers),
    nonce: undefined,
    open: (next) => opened.push(next),
    replace: (next) => opened.push(next),
  };
  const root = document.createElement("div");
  document.body.append(root);
  const app = mountScreen(root, context);
  await settle();
  flushSync();
  const close = () => {
    unmount(app);
    root.remove();
  };
  return { root, opened, close } satisfies Shown;
}

function showProjects(answers: Answers): Promise<Shown> {
  return show(answers, (target, context) => mount(ProjectsScreen, { target, props: { context } }));
}

function showProject(path: string, states: FileState[]): Promise<Shown> {
  const answers: Answers = new Map([[path, statusOf(path, states)]]);
  return show(answers, (target, context) => mount(ProjectScreen, { target, props: { context, project: label(path) } }));
}

describe("a project's card", () => {
  it("sums the states that need attention, or says the project is clean", async () => {
    const answers: Answers = new Map([
      ["/a/clean", statusOf("/a/clean", ["unchanged", "unchanged"])],
      ["/b/busy", statusOf("/b/busy", EVERY_STATE)],
    ]);
    shown = await showProjects(answers);

    const cards = [...shown.root.querySelectorAll(".projects li")];
    expect(texts(cards[0] as HTMLElement, ".summary .badge")).toEqual(["clean"]);
    expect(texts(cards[1] as HTMLElement, ".summary .badge")).toEqual([
      "1 conflicted",
      "1 modified",
      "1 missing",
      "1 unreadable",
    ]);
  });
});

describe("a project's status", () => {
  it("shows each file's state as its badge, conflicted files first", async () => {
    shown = await showProject("/b/busy", EVERY_STATE);

    expect(texts(shown.root, ".files tbody .badge")).toEqual([
      "conflicted",
      "unchanged",
      "modified",
      "missing",
      "unreadable",
    ]);
    const tones = [...shown.root.querySelectorAll(".files tbody .badge")].map((badge) => badge.className);
    expect(new Set(tones).size).toBe(EVERY_STATE.length);
  });

  it("offers Resolve as the main action of a conflicted file only", async () => {
    shown = await showProject("/b/busy", EVERY_STATE);

    const resolve = button(shown.root, "resolve conflicted.md");
    expect(resolve.className).toContain("btn-primary");
    expect(shown.root.querySelectorAll(".files tbody button")).toHaveLength(1);
    resolve.click();
    expect(shown.opened).toEqual([{ kind: "conflict", project: label("/b/busy"), file: label("conflicted.md") }]);
  });
});
