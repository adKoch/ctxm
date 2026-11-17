// The filter in the outline (REQ-008 §2a.3): a template whose shown name matches stays, with the path from its base
// down to it; every other line is hidden. Matching is the Library's (`showsFilter`).

import { showsFilter } from "../shell/filter";
import type { OutlineNode } from "./model";

export interface ShownNode extends Omit<OutlineNode, "children"> {
  /** False for a line shown only as the path to a matching template. */
  matches: boolean;
  children: ShownNode[];
}

/** The lines the filter keeps, in the outline's order; with an empty filter, all of them. */
export function filteredOutline(roots: readonly OutlineNode[], filter: string): ShownNode[] {
  return roots.flatMap((node) => kept(node, filter));
}

/** The node as one shown line holding what it keeps, or nothing when neither it nor a line under it matches. */
function kept(node: OutlineNode, filter: string): ShownNode[] {
  const children = filteredOutline(node.children, filter);
  const matches = showsFilter(node.name.shown, filter);
  return matches || children.length > 0 ? [{ ...node, matches, children }] : [];
}
