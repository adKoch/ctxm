// The client's plan replies against the contract stub: `clashes` of getIncoming and getDraftPreview (REQ-010 d,
// contract 0.7.0) as the contract's `twoVersions` and `clashesUnread` examples hold them, and the stub's hostile group.

import { describe, expect, it } from "vitest";
import type { ClashGroup, PlanClashes } from "../src/lib/api/clash-types.ts";
import { CLASH_HOSTILE_ENTRY, CLASH_HOSTILE_TEMPLATE } from "../stub/clash-cases.ts";
import { ContractStub } from "../stub/contract.ts";
import { SEVERAL } from "../stub/draft-cases.ts";
import { GAME } from "../stub/project-cases.ts";
import { recordingClient } from "./helpers.ts";

/** The groups of clashes that were read; a case that expects them fails when they were not. */
function groupsOf(clashes: PlanClashes): ClashGroup[] {
  if (clashes.state === "unread") {
    throw new Error("the clashes were not read");
  }
  return clashes.groups;
}

/** A pin in one string to compare: `coding@2.0`, or `commit` and its full id. */
function named(group: ClashGroup, pin: "replaced" | "used"): string {
  const read = group[pin];
  switch (read.kind) {
    case "version":
      return `${group.template.raw}@${read.version}`;
    case "commit":
      return `commit ${read.commit}`;
    case "now":
      return "now";
  }
}

describe("a plan's clash warning", () => {
  // catches: the stub (so every screen test) answering an update without the contract's clash groups, with pins in another shape than the server sends, or with a remedy getIncoming never names.
  it("names the two versions an update's templates read, with no remedy", async () => {
    const { api } = recordingClient();
    const groups = groupsOf((await api.getIncoming(SEVERAL)).clashes);
    const [group] = groups;

    expect(group && [named(group, "replaced"), named(group, "used")]).toEqual(["coding@2.0", "coding@3.0"]);
    expect(groups.map((each) => each.removedBy)).toEqual(groups.map(() => null));
    expect(group?.entries.map((entry) => [entry.fragment.raw, entry.target.raw])).toEqual([
      ["coding/notes.md", "coding.md"],
    ]);
  });

  // catches: the remedy or a commit pin lost between the contract's example and the draft the stub answers.
  it("names the release that removes a draft's clash, and a commit pin as a commit", async () => {
    const { api } = recordingClient();
    const [remedied, atCommit] = groupsOf((await api.getDraftPreview(SEVERAL)).clashes);

    expect([remedied?.removedBy?.release.raw, remedied?.removedBy?.links.raw]).toEqual(["python@1.1", "coding@3.0"]);
    expect(atCommit && named(atCommit, "replaced")).toBe("commit 3f2c1a9e0b7d4c6f8a1e2b3c4d5e6f708192a3b4");
    expect(atCommit?.removedBy).toBeNull();
  });

  // catches: a plan that reads one version of every template answered without `clashes`, or as not read.
  it("answers that nothing clashes for a plan that reads one version of every template", async () => {
    const { api } = recordingClient();

    expect((await api.getIncoming(GAME)).clashes).toEqual({ state: "read", groups: [] });
  });

  // catches: clashes that could not be read answered with groups or a reason, so a screen shows "nothing clashes" or the store's words.
  it("answers the one word, and nothing else, for clashes a plan could not read", async () => {
    const stub = new ContractStub();
    stub.projects.loseClashes(SEVERAL);
    const { api } = recordingClient(stub);

    expect((await api.getIncoming(SEVERAL)).clashes).toEqual({ state: "unread" });
    expect((await api.getDraftPreview(SEVERAL)).clashes).toEqual({ state: "unread" });
  });

  // catches: a hostile name of a clash given raw where a screen displays it, so markup, quotes or an NBSP show raw.
  it("gives hostile names of a draft's clash as labels whose shown form is escaped", async () => {
    const { api } = recordingClient();
    const hostile = groupsOf((await api.getDraftPreview(SEVERAL)).clashes).at(-1);

    expect(hostile && [named(hostile, "replaced"), named(hostile, "used")]).toEqual([
      `${CLASH_HOSTILE_TEMPLATE}@2.0`,
      `${CLASH_HOSTILE_TEMPLATE}@3.0`,
    ]);
    expect(hostile?.entries[0]?.fragment.raw).toBe(CLASH_HOSTILE_ENTRY.fragment);
    const shown = [
      hostile?.template,
      hostile?.entries[0]?.fragment,
      hostile?.entries[0]?.target,
      hostile?.removedBy?.release,
    ];
    expect(shown.map((label) => label?.shown)).toEqual([
      '<img src=x onerror=\\"alert(1)\\">',
      'rules/\\"quoted\\"\\u{a0}notes.md',
      "no\\u{a0}break.md",
      "no\\u{a0}break@1.1",
    ]);
  });
});
