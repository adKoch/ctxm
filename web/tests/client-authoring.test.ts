// The API client's template editor operations on the contract stub: the read for editing, the saves and the check.

import { describe, expect, it } from "vitest";
import { ORIGIN, recordingClient } from "./helpers.ts";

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

  it("refuses an invalid variable name on a save, a create and a check as the server does, storing nothing", async () => {
    const { api } = recordingClient();
    const { commit } = await api.getLibrary();
    const kept = [{ kind: "kept" as const, fragment: "hooks/check.sh", target: "check.sh", render: false }];
    for (const name of ["1st", "a-b", "project", "true"]) {
      const variables = [
        { name: "fine", value: "" },
        { name, value: "x" },
      ];
      const edit = { name: "claude-base", readAt: commit, variables, entries: kept };
      const created = { ...edit, name: "base", entries: [] };
      const refused = { status: 422, word: "library-error" };
      await expect(api.saveTemplate(edit)).rejects.toMatchObject(refused);
      await expect(api.createTemplate(created)).rejects.toMatchObject(refused);
      await expect(api.checkTemplate("new", created)).rejects.toMatchObject(refused);
      await expect(api.checkTemplate("edit", edit)).rejects.toMatchObject(refused);
    }
    expect((await api.getLibrary()).commit).toBe(commit);
    await expect(api.getTemplateForEditing("base")).rejects.toMatchObject({ word: "template-not-found" });
  });

  it("names a refused variable escaped, with the core's reason once", async () => {
    const { api } = recordingClient();
    const { commit } = await api.getLibrary();
    const variables = [{ name: `a${String.fromCodePoint(0x202e)}b`, value: "" }];
    const created = api.createTemplate({ name: "base", readAt: commit, variables, entries: [] });
    const reason = "a variable name is letters, digits and `_`, not starting with a digit";
    const message = `template \`base\`: variable \`a\\u{202e}b\` is refused: ${reason}`;
    await expect(created).rejects.toMatchObject({ status: 422, word: "library-error", message });
  });
});
