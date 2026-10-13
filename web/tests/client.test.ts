// The API client: the token only as a Bearer header, requests only to /api/v1 on the page's origin, errors as the
// server names them.

import { describe, expect, it } from "vitest";
import { ApiClient, ApiError } from "../src/lib/api/client.ts";
import { ContractStub } from "../stub/contract.ts";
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
