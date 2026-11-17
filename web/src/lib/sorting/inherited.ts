// How a template list is sorted (REQ-007 §2.3, §2a.2–2a.3, amendment 1.1): by name A–Z, by fewest inherited first
// (the default) or by most inherited first. A template's count is every template its lineage lists (direct links,
// forked sources, indirect links), each once; a template whose `template.toml` cannot be read (no lineage) counts 0
// and sorts after the others with 0. Ties, and the name sort, go by raw name in code point order, as the server lists them.

import type { TemplateSummary } from "../api/types";

export type SortOrder = "name" | "fewest" | "most";

/** The order every template list starts in, and goes back to on a reload (REQ-007 amendment 1.1): bases first. */
export const DEFAULT_SORT: SortOrder = "fewest";

/** The choices in the order offered; the default is `DEFAULT_SORT`, not the first. */
export const SORT_ORDERS: readonly { order: SortOrder; label: string }[] = [
  { order: "name", label: "Name A–Z" },
  { order: "fewest", label: "Fewest inherited first" },
  { order: "most", label: "Most inherited first" },
];

/** How many templates a template inherits from: each template its lineage lists, once; 0 without a lineage. */
export function inheritedCount(template: TemplateSummary): number {
  if (template.lineage === null) {
    return 0;
  }
  return new Set(template.lineage.ancestors.map((ancestor) => ancestor.template.raw)).size;
}

/** Compares names by code point, as Rust's `String` sort (the server's list order) does; `<` compares UTF-16 units. */
export function compareNames(one: string, other: string): number {
  const ones = [...one];
  const others = [...other];
  for (let index = 0; index < Math.min(ones.length, others.length); index += 1) {
    const difference = (ones[index]?.codePointAt(0) ?? 0) - (others[index]?.codePointAt(0) ?? 0);
    if (difference !== 0) {
      return difference;
    }
  }
  return ones.length - others.length;
}

/** The templates in the chosen order, as a new list. */
export function sortedTemplates(templates: readonly TemplateSummary[], order: SortOrder): TemplateSummary[] {
  const byName = (one: TemplateSummary, other: TemplateSummary) => compareNames(one.name.raw, other.name.raw);
  if (order === "name") {
    return [...templates].sort(byName);
  }
  const direction = order === "fewest" ? 1 : -1;
  const unreadable = (template: TemplateSummary) => (template.lineage === null ? 1 : 0);
  return [...templates].sort(
    (one, other) =>
      direction * (inheritedCount(one) - inheritedCount(other)) ||
      unreadable(one) - unreadable(other) ||
      byName(one, other),
  );
}
