// The templates an outline places (REQ-008 §2a.1), read from the lineages the API answers: each library template and
// each missing one a lineage names, with the templates it sits under, and their place in the sort order.

import type { Ancestor, Label, TemplateSummary } from "../api/types";
import { compareNames, type SortOrder, sortedTemplates } from "../sorting/inherited";

/** A template an outline line stands under: one it links directly or was forked from. */
export interface Parent {
  key: string;
  forked: boolean;
}

export interface OutlineTemplate {
  key: string;
  name: Label;
  inLibrary: boolean;
  problem: string | null;
  /** Its direct links and forked sources, each once, in the answer's order; indirect ones are reached through them. */
  parents: Parent[];
}

export function outlineTemplates(templates: readonly TemplateSummary[]): Map<string, OutlineTemplate> {
  const byKey = new Map<string, OutlineTemplate>();
  for (const { name, problem, lineage } of templates) {
    const own = { key: name.raw, name, inLibrary: true, problem: problem ?? lineage?.problem ?? null, parents: [] };
    byKey.set(name.raw, own);
  }
  for (const { name, lineage } of templates) {
    for (const ancestor of lineage?.ancestors ?? []) {
      if (ancestor.kind !== "indirect" && ancestor.template.raw !== name.raw) {
        addParent(byKey, byKey.get(name.raw) as OutlineTemplate, ancestor);
      }
    }
  }
  return byKey;
}

/** Adds `ancestor` under `template`, and the ancestor itself when the library does not list it. */
function addParent(byKey: Map<string, OutlineTemplate>, template: OutlineTemplate, ancestor: Ancestor): void {
  const key = ancestor.template.raw;
  if (!byKey.has(key)) {
    byKey.set(key, { key, name: ancestor.template, inLibrary: ancestor.inLibrary, problem: null, parents: [] });
  }
  const forked = ancestor.kind === "forked";
  const known = template.parents.find((parent) => parent.key === key);
  // Linked and forked from one template: one line, with the "forked" pill.
  if (known === undefined) {
    template.parents.push({ key, forked });
  } else {
    known.forked ||= forked;
  }
}

/** Each template's place in the sort order; a missing template comes after the library's, by name. */
export function ranks(
  templates: readonly TemplateSummary[],
  order: SortOrder,
  keys: readonly string[],
): Map<string, number> {
  const rank = new Map(sortedTemplates(templates, order).map((template, index) => [template.name.raw, index]));
  for (const key of keys.filter((each) => !rank.has(each)).sort(compareNames)) {
    rank.set(key, rank.size);
  }
  return rank;
}
