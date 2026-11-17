// The library as an indented outline (REQ-008 §2a.1–2a.3): bases are the roots, and each template sits under every
// template it links directly, or was forked from (with its "forked" pill), built from the lineages the API already
// answers (no API change, §3). A template with two parents appears under each in the same way, with its whole branch
// every time (REQ-008 amendment 1). A missing template is a root saying "not in the library"; a link loop is walked
// from one of its templates, and a link back to a template on the way down is not followed, so it ends.

import type { Label, TemplateSummary } from "../api/types";
import type { SortOrder } from "../sorting/inherited";
import { type OutlineTemplate, outlineTemplates, type Parent, ranks } from "./templates";

export interface OutlineNode {
  /** The raw name: unique among siblings; a template with two parents shows at more than one place. */
  key: string;
  /** Where the line is: the raw names from its root down to it, each URI-encoded, joined by `/`; unique. */
  place: string;
  name: Label;
  /** False for a template a lineage names that the library does not hold. */
  inLibrary: boolean;
  /** The template's own problem, else its lineage's (a missing link, a loop); null without one. */
  problem: string | null;
  /** Forked from the template it sits under, rather than linking it. */
  forked: boolean;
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
  /** The templates the roots found so far reach. */
  readonly #reached = new Set<string>();

  constructor(templates: readonly TemplateSummary[], order: SortOrder) {
    this.#templates = outlineTemplates(templates);
    this.#rank = ranks(templates, order, [...this.#templates.keys()]);
    for (const template of this.#templates.values()) {
      for (const parent of template.parents) {
        this.#children.set(parent.key, [...(this.#children.get(parent.key) ?? []), { ...parent, key: template.key }]);
      }
    }
  }

  /** The roots in the sort order, a loop's root among the bases, each with its branch. */
  roots(): OutlineNode[] {
    const keys = this.#sorted(this.#rootKeys().map((key) => ({ key })));
    return keys.map(({ key }) => this.#walk({ key, forked: false }, null, new Set()));
  }

  /** The bases, then for what no base reaches (a loop, or under one) a template on each loop. */
  #rootKeys(): string[] {
    const inOrder = this.#sorted([...this.#templates.values()]);
    const keys = inOrder.filter((template) => template.parents.length === 0).map((root) => root.key);
    for (const key of keys) {
      this.#reach(key);
    }
    for (const template of inOrder) {
      if (!this.#reached.has(template.key)) {
        const key = this.#onLoop(template.key);
        this.#reach(key);
        keys.push(key);
      }
    }
    return keys;
  }

  /** Marks `start` and every template under it reached. */
  #reach(start: string): void {
    const pending = [start];
    for (let key = pending.pop(); key !== undefined; key = pending.pop()) {
      if (!this.#reached.has(key)) {
        this.#reached.add(key);
        pending.push(...(this.#children.get(key) ?? []).map((each) => each.key));
      }
    }
  }

  /** The node of `child` below the place `above` (null at the top), with its whole branch; `path` holds the way here. */
  #walk(child: Parent, above: string | null, path: Set<string>): OutlineNode {
    const { key, name, inLibrary, problem } = this.#templates.get(child.key) as OutlineTemplate;
    const place = above === null ? encodeURIComponent(key) : `${above}/${encodeURIComponent(key)}`;
    path.add(key);
    // A link back to a template on the way here closes a loop: it is not followed, so each walk ends.
    const children = this.#sorted(this.#children.get(key) ?? []).filter((each) => !path.has(each.key));
    const node: OutlineNode = { key, place, name, inLibrary, problem, forked: child.forked, children: [] };
    node.children = children.map((each) => this.#walk(each, place, path));
    path.delete(key);
    return node;
  }

  /** A template on the loop above `start`: climb the first parent not yet reached until a template comes back. */
  #onLoop(start: string): string {
    const seen = new Set<string>();
    let key = start;
    while (!seen.has(key)) {
      seen.add(key);
      const parent = this.#templates.get(key)?.parents.find((each) => !this.#reached.has(each.key));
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
