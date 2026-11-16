// How each kind of ancestor looks (REQ-006 §2a.1): its own badge colour and its own word, so the kind is never told by
// colour alone. The tones are the look's (`../ui/status.ts`), whose colours the contrast test checks in both themes.

import type { Ancestor } from "../api/types";
import type { Tone } from "../ui/status";

export type AncestorKind = Ancestor["kind"];

export interface KindLook {
  tone: Tone;
  /** The badge's word. */
  word: string;
}

/** No two kinds share a tone or a word. */
export const KIND_LOOKS: Readonly<Record<AncestorKind, KindLook>> = {
  direct: { tone: "info", word: "direct" },
  indirect: { tone: "neutral", word: "indirect" },
  forked: { tone: "accent", word: "forked" },
};
