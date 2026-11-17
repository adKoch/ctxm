// Which kinds of ancestor carry a pill (REQ-006 §2a.1, amendment 2): the section title says direct or indirect, so
// only a forked source gets a pill, whose word says it, so the kind is never told by colour alone. The tones are the
// look's (`../ui/status.ts`), whose colours the contrast test checks in both themes.

import type { Ancestor } from "../api/types";
import type { Tone } from "../ui/status";

export type AncestorKind = Ancestor["kind"];

export interface KindPill {
  tone: Tone;
  /** The pill's word. */
  word: string;
}

/** The pill of each kind that has one; direct and indirect ancestors have none. */
export const KIND_PILLS: Readonly<Partial<Record<AncestorKind, KindPill>>> = {
  forked: { tone: "accent", word: "forked" },
};
