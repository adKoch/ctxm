// The API client: the token only as a Bearer header, requests only to /api/v1 on the page's origin, errors as the
// server names them.
// Over 200 lines (clean-code rule 11): TSK-093's scope held this file only; the split is proposed (client-test-file-size).

import { describe, expect, it } from "vitest";
import { ApiClient, ApiError } from "../src/lib/api/client.ts";
import type { ComposeRequest } from "../src/lib/api/types.ts";
import { ContractStub, HOSTILE } from "../stub/contract.ts";
import { ORIGIN, stubFetch, TOKEN } from "./helpers.ts";

function recordingClient(stub = new ContractStub()) {
  const calls: { url: string; init: RequestInit }[] = [];
  const fetchStub = stubFetch(stub);
  const api = new ApiClient({
    token: TOKEN,
    origin: ORIGIN,
    fetch: (url, init) => {
      calls.push({ url, init });
      return fetchStub(url, init);
    },
  });
  return { api, calls };
}

describe("ApiClient", () => {
  it("sends the token as the Bearer header only, with no cookies", async () => {
    const { api, calls } = recordingClient();
    await api.getLibrary();
    await api.getTemplate("rust");

    for (const { url, init } of calls) {
      expect(new Headers(init.headers).get("Authorization")).toBe(`Bearer ${TOKEN}`);
      expect(init.credentials).toBe("omit");
      expect(init.redirect).toBe("error");
      expect(url).not.toContain(TOKEN);
    }
  });

  it("requests only /api/v1 on the page's origin, whatever the name holds", async () => {
    const { api, calls } = recordingClient();
    await api.getTemplate("//evil.example/x").catch(() => undefined);
    await api.getFragment("../../etc/passwd?x=1#y").catch(() => undefined);
    await api.previewTemplate("http://evil.example").catch(() => undefined);

    expect(calls.map(({ url }) => new URL(url).origin)).toEqual([ORIGIN, ORIGIN, ORIGIN]);
    expect(calls.map(({ url }) => new URL(url).pathname)).toEqual([
      "/api/v1/templates/detail",
      "/api/v1/fragments",
      "/api/v1/templates/preview",
    ]);
    expect(new URL(calls[1]?.url ?? "").searchParams.get("path")).toBe("../../etc/passwd?x=1#y");
  });

  it("sends project paths raw in the query, and a file only when asked", async () => {
    const { api, calls } = recordingClient();
    await api.getLocalDiff("//evil.example/x").catch(() => undefined);
    await api.getIncoming("/home/me/game", "../a b.md").catch(() => undefined);
    await api.getConflict("/home/me/game", "?file=x#y").catch(() => undefined);

    const urls = calls.map(({ url }) => new URL(url));
    expect(urls.map((url) => url.origin + url.pathname)).toEqual([
      `${ORIGIN}/api/v1/projects/diff`,
      `${ORIGIN}/api/v1/projects/incoming`,
      `${ORIGIN}/api/v1/projects/conflict`,
    ]);
    expect([...(urls[0]?.searchParams.keys() ?? [])]).toEqual(["project"]);
    expect(urls[0]?.searchParams.get("project")).toBe("//evil.example/x");
    expect(urls[1]?.searchParams.get("file")).toBe("../a b.md");
    expect(urls[2]?.searchParams.get("file")).toBe("?file=x#y");
  });

  it("posts a resolution as JSON with the token, to the resolution operations only", async () => {
    const { api, calls } = recordingClient();
    const request = { project: "/home/me/game", file: "CLAUDE.md" };
    await api.planResolution(request).catch(() => undefined);
    await api.resolveConflict({ ...request, planId: "0".repeat(64) }).catch(() => undefined);

    expect(calls.map(({ url, init }) => `${init.method} ${new URL(url).pathname}`)).toEqual([
      "POST /api/v1/projects/resolution/plan",
      "POST /api/v1/projects/resolution",
    ]);
    expect(calls.map(({ init }) => new Headers(init.headers).get("Content-Type"))).toEqual([
      "application/json",
      "application/json",
    ]);
    expect(JSON.parse(String(calls[1]?.init.body))).toEqual({ ...request, planId: "0".repeat(64) });
  });

  it("throws the server's word and message", async () => {
    const { api } = recordingClient();
    const refusal = await api.getTemplate("no-such-template").catch((error: unknown) => error);

    expect(refusal).toBeInstanceOf(ApiError);
    expect(refusal).toMatchObject({ status: 404, word: "template-not-found" });
  });

  it("reports an unreachable server and an answer without an error body", async () => {
    const down = new ApiClient({ token: TOKEN, origin: ORIGIN, fetch: () => Promise.reject(new TypeError("down")) });
    await expect(down.getLibrary()).rejects.toMatchObject({ word: "unreachable" });

    const odd = new ApiClient({
      token: TOKEN,
      origin: ORIGIN,
      fetch: async () => new Response("<html>", { status: 502 }),
    });
    await expect(odd.getLibrary()).rejects.toMatchObject({ word: "bad-response", status: 502 });
  });
});

describe("the library writes on the stub", () => {
  it("composes with a follow flag per source and a description, and answers what it stored", async () => {
    const { api, calls } = recordingClient();
    const sources = [{ template: "claude-base", follow: true }];
    const composed = await api.composeTemplate({ name: "team", sources, description: "# Team\nRules." });

    expect(JSON.parse(String(calls[0]?.init.body))).toEqual({ name: "team", sources, description: "# Team\nRules." });
    expect(composed.sources).toEqual([{ template: { raw: "claude-base", shown: "claude-base" }, follow: true }]);
    expect(composed.description).toEqual({ raw: "# Team\nRules.", shown: "# Team\\nRules." });
    expect(composed.forkedFrom).toEqual([]);
    expect((await api.getTemplate("team")).items).toEqual([{ kind: "link", template: composed.sources[0]?.template }]);
  });

  it("refuses a copied and a followed source that clash, naming both", async () => {
    const { api } = recordingClient();
    const sources = [
      { template: "claude-base", follow: false },
      { template: HOSTILE.zwsp, follow: true },
    ];
    const refusal = await api.composeTemplate({ name: "team", sources }).catch((error: unknown) => error);

    expect(refusal).toMatchObject({ status: 409, word: "entry-clash" });
    expect((refusal as ApiError).message).toContain(
      "copied source `claude-base` and followed source `zero\\u{200b}width`",
    );
    await expect(api.getTemplate("team")).rejects.toMatchObject({ word: "template-not-found" });
  });

  it("refuses the old single join choice", async () => {
    const { api } = recordingClient();
    const old = { name: "team", join: "link", sources: ["rust"] } as unknown as ComposeRequest;

    await expect(api.composeTemplate(old)).rejects.toMatchObject({ status: 400, word: "bad-request" });
  });

  it("saves a description read at the template's commit, then refuses a save read before it", async () => {
    const { api, calls } = recordingClient();
    const { commit } = await api.getTemplate("claude-base");
    const saved = await api.setTemplateDescription({ name: "claude-base", readAt: commit, description: "# Base" });

    expect(calls.at(-1)?.url).toBe(`${ORIGIN}/api/v1/templates/description`);
    expect(saved.description.raw).toBe("# Base");
    expect(saved.commit).not.toBe(commit);
    expect((await api.getTemplate("claude-base")).description?.raw).toBe("# Base");
    const again = api.setTemplateDescription({ name: "claude-base", readAt: commit, description: "# Old" });
    await expect(again).rejects.toMatchObject({ status: 409, word: "library-changed" });
  });

  it("refuses a description for a name that is no local template", async () => {
    const { api } = recordingClient();
    const { commit } = await api.getTemplate("rust");
    const save = api.setTemplateDescription({ name: "no-such-template", readAt: commit, description: "x" });

    await expect(save).rejects.toMatchObject({ status: 404, word: "template-not-found" });
  });
});

describe("the template editor on the stub", () => {
  it("reads a template with contents and marks, and saves an edit read at its commit", async () => {
    const { api, calls } = recordingClient();
    const read = await api.getTemplateForEditing("claude-base");
    const files = read.entries.map((entry) => (entry.kind === "file" ? [entry.withheld, entry.marks] : entry.kind));
    expect(files).toEqual([[false, []], [true, []], [false, ["executable", "script"]], "directory"]);
    const entries = [{ kind: "kept" as const, fragment: "hooks/check.sh", target: "check.sh", render: false }];
    const saved = await api.saveTemplate({ name: "claude-base", readAt: read.commit, variables: [], entries });

    expect(calls.at(-1)?.url).toBe(`${ORIGIN}/api/v1/templates/edit`);
    expect([saved.change, saved.codeRunningEntries, saved.removed.length]).toEqual(["changed", 1, 2]);
    const again = api.saveTemplate({ name: "claude-base", readAt: read.commit, variables: [], entries });
    await expect(again).rejects.toMatchObject({ status: 409, word: "library-changed" });
  });

  it("creates a template from written content and refuses a taken name or a secret", async () => {
    const { api } = recordingClient();
    const { commit } = await api.getLibrary();
    const content = { encoding: "utf-8" as const, text: "#!/bin/sh\n" };
    const hook = { kind: "written" as const, path: "a.sh", content, executable: true, target: "a.sh", render: false };
    const created = await api.createTemplate({ name: "base", readAt: commit, variables: [], entries: [hook] });

    expect([created.change, created.written[0]?.raw]).toEqual(["created", "base/a.sh"]);
    expect(created.entries[0]).toMatchObject({ marks: ["executable", "script"] });
    expect((await api.getTemplateForEditing("base")).entries[0]).toMatchObject({ content, ownPath: { raw: "a.sh" } });
    const taken = api.createTemplate({ name: "base", readAt: created.commit, variables: [], entries: [hook] });
    await expect(taken).rejects.toMatchObject({ status: 409, word: "template-exists" });
    const secret = { ...hook, target: ".env" };
    const refused = api.createTemplate({ name: "x", readAt: created.commit, variables: [], entries: [secret] });
    await expect(refused).rejects.toMatchObject({ status: 403, word: "denied-path" });
  });

  it("checks a draft with a save's marks and refusals, and stores nothing", async () => {
    const { api, calls } = recordingClient();
    const { commit } = await api.getLibrary();
    const text = (body: string) => ({ encoding: "utf-8" as const, text: body });
    const file = (path: string, body: string, executable = false) => ({
      kind: "written" as const,
      path,
      content: text(body),
      executable,
      target: path,
      render: false,
    });
    const entries = [
      file(".claude/settings.json", '{"hooks":{}}'),
      file("run.sh", "#!/bin/sh\n", true),
      file("a.md", "a"),
    ];
    const checked = await api.checkTemplate("new", { name: "base", readAt: commit, variables: [], entries });

    expect(calls.at(-1)?.url).toBe(`${ORIGIN}/api/v1/templates/check?save=new`);
    const marks = checked.entries.map((entry) => (entry.kind === "fragment" ? entry.marks : []));
    expect([marks, checked.commit, checked.change]).toEqual([
      [["claude-settings"], ["executable", "script"], []],
      commit,
      "created",
    ]);
    expect((await api.getLibrary()).commit).toBe(commit);
    await expect(api.getTemplateForEditing("base")).rejects.toMatchObject({ word: "template-not-found" });
    const edit = api.checkTemplate("edit", { name: "base", readAt: commit, variables: [], entries });
    await expect(edit).rejects.toMatchObject({ status: 404, word: "template-not-found" });
  });
});
