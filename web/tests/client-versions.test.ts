// The client's template versions against the contract stub: the list, the read at a version, and the refusals the
// server gives (the grammar, an unknown version or template, a parameter a read does not name).

import { describe, expect, it } from "vitest";
import { ApiError } from "../src/lib/api/client.ts";
import { ContractStub } from "../stub/contract.ts";
import { recordingClient, TOKEN } from "./helpers.ts";

/** What a refused call threw, as the word and status the screen shows. */
async function refusalOf(call: Promise<unknown>): Promise<[number, string]> {
  const error = await call.then(
    () => undefined,
    (thrown: unknown) => thrown,
  );
  expect(error).toBeInstanceOf(ApiError);
  const refused = error as ApiError;
  return [refused.status, refused.word];
}

describe("listTemplateVersions", () => {
  // catches: the versions listed out of the server's order, so the selector's newest is not the latest release.
  it("lists a released template's versions, the latest first", async () => {
    const { api } = recordingClient();
    const listed = await api.listTemplateVersions("rust");
    expect(listed.versions.map((release) => release.version)).toEqual(["2.1-b", "2.1-a", "2.0"]);
  });

  // catches: a template never released answered with a version or a refusal, so its page offers no Latest.
  it("lists no version for a template never released", async () => {
    const { api } = recordingClient();
    const listed = await api.listTemplateVersions("claude-base");
    expect(listed.versions).toEqual([]);
  });

  // catches: an unknown template or a git name answered with versions, or refused with another word than the server's.
  it("refuses a template the library does not hold, and a git name", async () => {
    const { api } = recordingClient();
    expect(await refusalOf(api.listTemplateVersions("no-such-template"))).toEqual([404, "template-not-found"]);
    expect(await refusalOf(api.listTemplateVersions("a/.git"))).toEqual([400, "invalid-name"]);
  });
});

describe("a read at a version", () => {
  // catches: the version dropped from the request, so a released version's page shows the library as it is now.
  it("answers the release it names, and the library as it is now without one", async () => {
    const { api } = recordingClient();
    const earlier = await api.getTemplate("rust", "2.0");
    expect([earlier.version, earlier.description?.raw]).toEqual(["2.0", "Rust projects (2.0)"]);
    expect((await api.getTemplate("rust")).version).toBeNull();
  });

  // catches: a version outside the grammar answered or refused with another word, so a page shows what the server never sends.
  it("refuses a malformed version as invalid-version, naming no commit", async () => {
    const { api } = recordingClient();
    for (const version of ["..", "2.0@1", "2.01", "2.0-a.lock", ""]) {
      expect(await refusalOf(api.getTemplate("rust", version))).toEqual([400, "invalid-version"]);
    }
  });

  // catches: an unknown version answered with the latest, so a page shows the library now as a release.
  it("refuses a version the template has no release of as version-not-found", async () => {
    const { api } = recordingClient();
    expect(await refusalOf(api.getTemplate("rust", "9.9"))).toEqual([404, "version-not-found"]);
    expect(await refusalOf(api.previewTemplate("claude-base", "2.0"))).toEqual([404, "version-not-found"]);
  });
});

describe("a query the server closes", () => {
  const ask = (url: string) =>
    new ContractStub().answer({
      method: "GET",
      url,
      authorization: `Bearer ${TOKEN}`,
      contentType: null,
      body: null,
    });

  // catches: the stub answering a read the server refuses (a version on a fragment, no name), so a screen passes against the stub and fails on the server.
  it("refuses a version on a fragment, a missing name and an unknown parameter as a bad request", () => {
    const refused = [
      "/api/v1/fragments?path=rust%2FCLAUDE.md&version=2.0",
      "/api/v1/templates/versions?version=2.0",
      "/api/v1/templates/detail?version=2.0",
      "/api/v1/templates/versions?name=rust&at=2.0",
    ];
    for (const url of refused) {
      expect([url, ask(url).status, (ask(url).body as { error: string }).error]).toEqual([url, 400, "bad-request"]);
    }
  });
});
