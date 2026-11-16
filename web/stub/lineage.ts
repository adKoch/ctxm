// What a stub template inherits from, walked as the core's `library::lineage` walks it (REQ-006): direct links first,
// then the templates reached through them depth first, each once, then the `forked-from` sources. A missing link or a
// cycle is the answer's problem, never a refusal.

import type { Ancestor, Lineage, Template } from "../src/lib/api/types.ts";
import { label, shownOf } from "./names.ts";

/** A template by its raw name, as the stub's library holds it; undefined when the library has none. */
export type ReadTemplate = (raw: string) => Template | undefined;

export function noLineage(): Lineage {
  return { ancestors: [], problem: null };
}

export function lineageOf(template: Template, read: ReadTemplate): Lineage {
  const walk = new Walk(template.name.raw, read);
  for (const linked of walk.listLinks(template, () => ({ kind: "direct" }))) {
    walk.expand(linked);
  }
  walk.listForks(template);
  return walk.lineage;
}

type Kind = { kind: "direct" } | { kind: "indirect"; via: string };

class Walk {
  readonly lineage = noLineage();
  readonly #read: ReadTemplate;
  readonly #stack: string[];
  readonly #listed: Set<string>;
  readonly #walked = new Set<string>();

  constructor(asked: string, read: ReadTemplate) {
    this.#read = read;
    this.#stack = [asked];
    this.#listed = new Set([asked]);
  }

  /** Lists the links of `owner` not listed yet and returns every link to walk on: those not closing a cycle. */
  listLinks(owner: Template, kind: (owner: string) => Kind): string[] {
    const onward: string[] = [];
    for (const linked of links(owner)) {
      if (this.#closesCycle(linked)) {
        continue;
      }
      if (!this.#listed.has(linked)) {
        this.#listed.add(linked);
        this.#add(linked, kind(owner.name.raw));
      }
      onward.push(linked);
    }
    return onward;
  }

  expand(name: string): void {
    if (this.#walked.has(name)) {
      return;
    }
    this.#walked.add(name);
    const template = this.#load(name);
    if (template === undefined) {
      return;
    }
    this.#stack.push(name);
    for (const linked of this.listLinks(template, (via) => ({ kind: "indirect", via }))) {
      this.expand(linked);
    }
    this.#stack.pop();
  }

  listForks(template: Template): void {
    for (const source of template.forkedFrom) {
      const at = source.raw.lastIndexOf("@");
      const name = at < 0 ? source.raw : source.raw.slice(0, at);
      const commit = at < 0 ? null : label(source.raw.slice(at + 1));
      this.lineage.ancestors.push({
        kind: "forked",
        template: label(name),
        commit,
        inLibrary: this.#read(name) !== undefined,
      });
    }
  }

  #load(name: string): Template | undefined {
    const template = this.#read(name);
    if (template === undefined) {
      const from = this.#stack.at(-1) ?? "";
      this.#note(`template \`${shownOf(from)}\` links \`${shownOf(name)}\`, which does not exist`);
    }
    return template;
  }

  #closesCycle(linked: string): boolean {
    const start = this.#stack.indexOf(linked);
    if (start < 0) {
      return false;
    }
    const path = [...this.#stack.slice(start), linked].map(shownOf);
    this.#note(`templates link in a cycle: ${path.join(" -> ")}`);
    return true;
  }

  #add(name: string, kind: Kind): void {
    const inLibrary = this.#read(name) !== undefined;
    const ancestor: Ancestor =
      kind.kind === "direct"
        ? { kind: "direct", template: label(name), inLibrary }
        : { kind: "indirect", template: label(name), via: label(kind.via), inLibrary };
    this.lineage.ancestors.push(ancestor);
  }

  #note(problem: string): void {
    this.lineage.problem ??= problem;
  }
}

function links(template: Template): string[] {
  return template.items.flatMap((item) => (item.kind === "link" ? [item.template.raw] : []));
}
