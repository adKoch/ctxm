// The library as an indented outline (REQ-008 §2a.1–2a.3): bases are the roots, and each template sits under every
// template it links directly, or was forked from (with its "forked" pill), built from the lineages the API already
// answers (no API change, §3). A template with two parents appears under both: in full the first time, then as one
// line marked "also under …" without its children, so a diamond never repeats a whole branch. A missing template is
// a root saying "not in the library"; a link loop is walked from one of its templates and shown once.

import type { Label, TemplateSummary } from "../api/types";
import type { SortOrder } from "../sorting/inherited";
import { type OutlineTemplate, outlineTemplates, type Parent, ranks } from "./templates";

export interface OutlineNode {
  /** The raw name. Only a template's first appearance has children, so a key with children is unique. */
  key: string;
  name: Label;
  /** False for a template a lineage names that the library does not hold. */
  inLibrary: boolean;
  /** The template's own problem, else its lineage's (a missing link, a loop); null without one. */
  problem: string | null;
  /** Forked from the template it sits under, rather than linking it. */
  forked: boolean;
  /** On a later appearance: the parent it appears under first, `under: null` when that is the top level. */
  alsoUnder: { under: Label | null } | null;
  children: OutlineNode[];
}

/** The outline's roots, each holding its branch; siblings in the sort order. */
export function libraryOutline(templates: readonly TemplateSummary[], order: SortOrder): OutlineNode[] {
  return new OutlineBuilder(templates, order).roots();
}

class OutlineBuilder {
  readonly #templates: Map<string, OutlineTemplate>;
  readonly #rank: Map<string, number>;
  readonly #children = new Map<string, Parent[]>();
  /** Where each template appears first: its parent's name, or null at the top level. */
  readonly #placed = new Map<string, Label | null>();

  constructor(templates: readonly TemplateSummary[], order: SortOrder) {
    this.#templates = outlineTemplates(templates);
    this.#rank = ranks(templates, order, [...this.#templates.keys()]);
    for (const template of this.#templates.values()) {
      for (const parent of template.parents) {
        this.#children.set(parent.key, [...(this.#children.get(parent.key) ?? []), { ...parent, key: template.key }]);
      }
    }
  }

  roots(): OutlineNode[] {
    const inOrder = this.#sorted([...this.#templates.values()]);
    const roots = inOrder.filter((template) => template.parents.length === 0).map((root) => this.#rootAt(root.key));
    // What no base reaches is in a loop, or under one: each loop is walked from a template on it.
    for (const template of inOrder) {
      if (!this.#placed.has(template.key)) {
        roots.push(this.#rootAt(this.#onLoop(template.key)));
      }
    }
    return this.#sorted(roots);
  }

  #rootAt(key: string): OutlineNode {
    return this.#walk({ key, forked: false }, null, new Set());
  }

  /** The node of `child` under `under`, with its branch unless it appeared before; `path` holds the way here. */
  #walk(child: Parent, under: Label | null, path: Set<string>): OutlineNode {
    const { key, name, inLibrary, problem } = this.#templates.get(child.key) as OutlineTemplate;
    const node: OutlineNode = { key, name, inLibrary, problem, forked: child.forked, alsoUnder: null, children: [] };
    if (this.#placed.has(key)) {
      return { ...node, alsoUnder: { under: this.#placed.get(key) ?? null } };
    }
    this.#placed.set(key, under);
    path.add(key);
    // A link back to a template on the way here closes a loop: that template is shown once, where it was met first.
    const children = this.#sorted(this.#children.get(key) ?? []).filter((each) => !path.has(each.key));
    node.children = children.map((each) => this.#walk(each, name, path));
    path.delete(key);
    return node;
  }

  /** A template on the loop above `start`: climb the first parent not yet placed until a template comes back. */
  #onLoop(start: string): string {
    const seen = new Set<string>();
    let key = start;
    while (!seen.has(key)) {
      seen.add(key);
      const parent = this.#templates.get(key)?.parents.find((each) => !this.#placed.has(each.key));
      if (parent === undefined) {
        return key;
      }
      key = parent.key;
    }
    return key;
  }

  #sorted<Keyed extends { key: string }>(items: Keyed[]): Keyed[] {
    return [...items].sort((one, other) => (this.#rank.get(one.key) ?? 0) - (this.#rank.get(other.key) ?? 0));
  }
}
