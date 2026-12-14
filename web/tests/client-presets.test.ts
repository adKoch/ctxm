// The client's contract 0.8.0 preset and template-instance operations against the contract stub: format-2 templates,
// `previewTemplate` with `preset=`, `unrendered` targets, multi-instance projects, and `preset=` query refusals.

import { describe, expect, it } from "vitest";
import { ApiError } from "../src/lib/api/client.ts";
import { ContractStub, MULTI } from "../stub/contract.ts";
import { recordingClient, TOKEN } from "./helpers.ts";

async function refusalOf(call: Promise<unknown>): Promise<[number, string]> {
  const error = await call.then(
    () => undefined,
    (thrown: unknown) => thrown,
  );
  expect(error).toBeInstanceOf(ApiError);
  const refused = error as ApiError;
  return [refused.status, refused.word];
}

describe("contract 0.8.0 presets and instances", () => {
  // catches: `getTemplate` dropping `format` or `presets` on a format-2 template in the client or stub.
  it("reads format 2 and preset summaries on getTemplate", async () => {
    const { api } = recordingClient();
    const agent = await api.getTemplate("agent");
    expect(agent.format).toBe(2);
    expect(agent.presets.map((preset) => [preset.name.raw, preset.source])).toEqual([
      ["claude", "library"],
      ["strict", "template"],
    ]);
  });

  // catches: `previewTemplate` dropping `presets`, failing to encode `preset=`, or omitting `unrendered`.
  it("sends preset= on previewTemplate and returns presets and unrendered flags", async () => {
    const { api, calls } = recordingClient();
    const preview = await api.previewTemplate("agent", undefined, ["claude"]);
    const sent = new URL(calls[0]?.url ?? "");
    expect(sent.searchParams.get("preset")).toBe("claude");
    expect(preview.presets.map((preset) => preset.raw)).toEqual(["claude"]);
    expect(preview.entries.map((entry) => [entry.target.raw, entry.unrendered])).toEqual([
      ["CLAUDE.md", false],
      ["{{ project.name }}-notes.md", true],
    ]);
  });

  // catches: unknown or malformed `preset=` values accepted by the stub instead of matching server refusals.
  it("refuses unknown presets with 422 library-error and malformed preset= with 400 bad-request", async () => {
    const { api } = recordingClient();
    expect(await refusalOf(api.previewTemplate("agent", undefined, ["missing"]))).toEqual([422, "library-error"]);

    const stub = new ContractStub();
    const expected = stub.examples.of("previewTemplate", "400", "unreadableValue");
    for (const bad of ["preset=", "preset=a,a", "preset=../x"]) {
      const answer = stub.answer({
        method: "GET",
        url: `/api/v1/templates/preview?name=agent&${bad}`,
        authorization: `Bearer ${TOKEN}`,
        contentType: null,
        body: null,
      });
      expect([bad, answer.status, answer.body]).toEqual([bad, 400, expected]);
    }
  });

  // catches: multi-instance projects losing `presets`, `label`, or `instances` in `getProjectStatus` or `getIncoming`.
  it("exposes presets, canonical labels, and instances on multi-instance projects", async () => {
    const { api } = recordingClient();
    const status = await api.getProjectStatus(MULTI);
    expect(
      status.templates.map((applied) => [applied.name.raw, applied.presets.map((p) => p.raw), applied.label.raw]),
    ).toEqual([
      ["agent", ["claude"], "agent(claude)"],
      ["agent", ["codex"], "agent(codex)"],
    ]);
    const incoming = await api.getIncoming(MULTI);
    expect(incoming.templates.map((t) => t.raw)).toEqual(["agent(claude)", "agent(codex)"]);
    expect(incoming.instances.map((i) => [i.template.raw, i.presets.map((p) => p.raw), i.label.raw])).toEqual([
      ["agent", ["claude"], "agent(claude)"],
      ["agent", ["codex"], "agent(codex)"],
    ]);
  });
});
