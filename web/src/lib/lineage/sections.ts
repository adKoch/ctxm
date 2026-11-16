// The two sections of a lineage (REQ-006 amendment 1): what a template inherits directly (its links and the templates
// it was forked from), open at first, and what it inherits through those links, closed at first. The answer's order
// is kept inside each section; a section with nothing in it is left out.

import type { Ancestor } from "../api/types";

export interface LineageSection {
  key: "direct" | "indirect";
  title: string;
  openAtFirst: boolean;
  ancestors: Ancestor[];
}

export function sectionsOf(ancestors: readonly Ancestor[]): LineageSection[] {
  const sections: LineageSection[] = [
    {
      key: "direct",
      title: "Inherits directly from",
      openAtFirst: true,
      ancestors: ancestors.filter((ancestor) => ancestor.kind !== "indirect"),
    },
    {
      key: "indirect",
      title: "Inherits indirectly from",
      openAtFirst: false,
      ancestors: ancestors.filter((ancestor) => ancestor.kind === "indirect"),
    },
  ];
  return sections.filter((section) => section.ancestors.length > 0);
}
