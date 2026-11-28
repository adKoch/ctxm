// The stub's plan clash warnings (REQ-010 d, contract 0.7.0), from the contract's `twoVersions` and `clashesUnread`
// examples of getIncoming and getDraftPreview. The project with several templates answers both operations with the
// examples' groups, then a group of the stub's own with hostile names the server can send (markup, quotes, an NBSP;
// it refuses control and invisible characters in a path before any plan); the draft's has a remedy, which
// getIncoming never names. `StubProjects.loseClashes` then makes its plans answer that the clashes could not be read.

import type { ClashGroup, ClashRemedy, PlanClashes } from "../src/lib/api/clash-types.ts";
import type { DraftPreview } from "../src/lib/api/draft-types.ts";
import type { Incoming } from "../src/lib/api/types.ts";
import type { ContractExamples } from "./examples.ts";
import { HOSTILE, label } from "./names.ts";

/** A plan's warning per plan reply of one project. */
export interface StubClashes {
  incoming: PlanClashes;
  draft: PlanClashes;
}

const NBSP = String.fromCodePoint(0xa0);

/** The template of the stub's hostile clash group: markup in its name. */
export const CLASH_HOSTILE_TEMPLATE = HOSTILE.markup;
/** Its fragment, with quotes and an NBSP, and its target, with an NBSP. */
export const CLASH_HOSTILE_ENTRY = { fragment: `rules/"quoted"${NBSP}notes.md`, target: `no${NBSP}break.md` } as const;

/** The examples' groups, then the hostile group: the draft's with a remedy, the update's without. */
export function twoVersionsClashes(examples: ContractExamples): StubClashes {
  const read = clashesOf(examples, "twoVersions");
  return { incoming: withHostileGroup(read.incoming, null), draft: withHostileGroup(read.draft, hostileRemedy()) };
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

function withHostileGroup(clashes: PlanClashes, removedBy: ClashRemedy | null): PlanClashes {
  if (clashes.state === "unread") {
    throw new Error("the contract's twoVersions example lost its groups");
  }
  return { state: "read", groups: [...clashes.groups, hostileGroup(removedBy)] };
}

/** The remedy of the draft's hostile group, its names hostile: only two version pins have one. */
function hostileRemedy(): ClashRemedy {
  return { release: label(`no${NBSP}break@1.1`), links: label(`${CLASH_HOSTILE_TEMPLATE}@3.0`) };
}

/** Two versions, every name hostile. */
function hostileGroup(removedBy: ClashRemedy | null): ClashGroup {
  return {
    template: label(CLASH_HOSTILE_TEMPLATE),
    replaced: { kind: "version", version: "2.0", commit: null },
    used: { kind: "version", version: "3.0", commit: null },
    removedBy,
    entries: [{ fragment: label(CLASH_HOSTILE_ENTRY.fragment), target: label(CLASH_HOSTILE_ENTRY.target) }],
  };
}
