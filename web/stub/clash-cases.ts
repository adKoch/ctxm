// The stub's plan clash warnings (REQ-010 d, contract 0.7.0), from the contract's `twoVersions` and `clashesUnread`
// examples of getIncoming and getDraftPreview. The project with several templates answers both operations with the
// examples' groups; the draft adds a group of the stub's own with hostile names and a remedy, which getIncoming never
// names. `StubProjects.loseClashes` then makes its plans answer that the clashes could not be read.

import type { ClashGroup, PlanClashes } from "../src/lib/api/clash-types.ts";
import type { DraftPreview } from "../src/lib/api/draft-types.ts";
import type { Incoming } from "../src/lib/api/types.ts";
import type { ContractExamples } from "./examples.ts";
import { HOSTILE, label } from "./names.ts";

/** A plan's warning per plan reply of one project. */
export interface StubClashes {
  incoming: PlanClashes;
  draft: PlanClashes;
}

/** The template of the stub's hostile clash group: markup in its name. */
export const CLASH_HOSTILE_TEMPLATE = HOSTILE.markup;
/** Its fragment, with an RLO, and its target, with a ZWSP. */
export const CLASH_HOSTILE_ENTRY = { fragment: `rules/${HOSTILE.rlo}`, target: `${HOSTILE.zwsp}.md` } as const;

/** The examples' groups; the draft's then the hostile group. */
export function twoVersionsClashes(examples: ContractExamples): StubClashes {
  const read = clashesOf(examples, "twoVersions");
  return { incoming: read.incoming, draft: withHostileGroup(read.draft) };
}

/** The word alone, as the contract's `clashesUnread` examples hold it. */
export function unreadClashes(examples: ContractExamples): StubClashes {
  return clashesOf(examples, "clashesUnread");
}

function clashesOf(examples: ContractExamples, example: string): StubClashes {
  const incoming = examples.of("getIncoming", "200", example) as Incoming;
  const draft = examples.of("getDraftPreview", "200", example) as DraftPreview;
  return { incoming: incoming.clashes, draft: draft.clashes };
}

function withHostileGroup(clashes: PlanClashes): PlanClashes {
  if (clashes.state === "unread") {
    throw new Error("the contract's twoVersions example lost its groups");
  }
  return { state: "read", groups: [...clashes.groups, hostileGroup()] };
}

/** Two versions, with a remedy, every name hostile: only two version pins have a remedy. */
function hostileGroup(): ClashGroup {
  return {
    template: label(CLASH_HOSTILE_TEMPLATE),
    replaced: { kind: "version", version: "2.0", commit: null },
    used: { kind: "version", version: "3.0", commit: null },
    removedBy: { release: label(`${HOSTILE.zwsp}@1.1`), links: label(`${CLASH_HOSTILE_TEMPLATE}@3.0`) },
    entries: [{ fragment: label(CLASH_HOSTILE_ENTRY.fragment), target: label(CLASH_HOSTILE_ENTRY.target) }],
  };
}
