// The stub's library: the contract's example templates and the stub's own, and the ones composed while it runs.

import type {
  Composed,
  ComposeRequest,
  ComposeSource,
  DescriptionRequest,
  FlatEntry,
  Flattened,
  Fragment,
  Template,
  TemplateItem,
  TemplateList,
  TemplateSummary,
} from "../src/lib/api/types.ts";
import { clash } from "./compose-clash.ts";
import type { ContractExamples } from "./examples.ts";
import { HOSTILE, HOSTILE_CONTENT, isDenylisted, label, refusal, type StubResponse, shownOf } from "./names.ts";
import {
  EXAMPLE_FRAGMENTS,
  MARKDOWN_FRAGMENTS,
  MARKDOWN_TEMPLATE,
  madeUp,
  markdownSamples,
  summaryOf,
} from "./stub-templates.ts";
import { isStorableName } from "./template-names.ts";

const COMPOSED_COMMIT = "9a8b7c6d5e4f30211a2b3c4d5e6f708192a3b4c5";
/** The library's commit after a description save. */
const DESCRIBED_COMMIT = "0b1c2d3e4f5061728394a5b6c7d8e9f0a1b2c3d4";

export class StubLibrary {
  #commit: string;
  readonly #examples: ContractExamples;
  readonly #summaries: TemplateSummary[];
  readonly #templates = new Map<string, Template>();
  /** Fragment files authored while the stub runs, by path; they hide a made-up fragment of the same path. */
  readonly written = new Map<string, Fragment>();

  constructor(examples: ContractExamples) {
    this.#examples = examples;
    const list = examples.of("listTemplates", "200", "two") as TemplateList;
    const linking = examples.of("getTemplate", "200", "linking") as Template;
    this.#commit = list.commit;
    this.#summaries = [...list.templates, summaryOf(linking, false)];
    for (const raw of Object.values(HOSTILE)) {
      this.#summaries.push({ name: label(raw), description: null, madeByCopy: false, problem: null });
    }
    this.#templates.set(linking.name.raw, linking);
    const markdown = markdownSamples();
    this.#summaries.push(summaryOf(markdown, false));
    this.#templates.set(MARKDOWN_TEMPLATE, markdown);
  }

  list(): TemplateList {
    return { commit: this.#commit, templates: this.#summaries };
  }

  get commit(): string {
    return this.#commit;
  }

  /** An authored template (stub/authoring.ts), stored as one commit: listed, read and previewed from then on. */
  store(template: Template, commit: string): void {
    const summary = this.#summaries.find((each) => each.name.raw === template.name.raw);
    if (summary === undefined) {
      this.#summaries.push(summaryOf(template, false));
    } else {
      summary.description = template.description;
    }
    this.#templates.set(template.name.raw, template);
    this.#commit = commit;
  }

  /** A known template, or one made up for a listed name: its own fragments and the contract's two examples. */
  template(raw: string): Template | undefined {
    const summary = this.#summaries.find((template) => template.name.raw === raw);
    if (summary === undefined) {
      return undefined;
    }
    return { ...(this.#templates.get(raw) ?? madeUp(summary)), commit: this.#commit };
  }

  preview(raw: string): Flattened | undefined {
    if (raw === "rust") {
      return this.#examples.of("previewTemplate", "200", "rust") as Flattened;
    }
    const template = this.template(raw);
    if (template === undefined) {
      return undefined;
    }
    return {
      template: template.name,
      commit: this.#commit,
      entries: this.#flatten(template),
      variables: template.variables,
    };
  }

  fragment(raw: string): Fragment | undefined {
    const written = this.written.get(raw);
    if (written !== undefined) {
      return structuredClone(written);
    }
    if (raw === "hooks/check.sh") {
      return this.#examples.of("getFragment", "200", "file") as Fragment;
    }
    if (raw === "skills/review") {
      return this.#examples.of("getFragment", "200", "directory") as Fragment;
    }
    if (!this.#holdsFragment(raw)) {
      return undefined;
    }
    const withheld = isDenylisted(raw);
    const text = MARKDOWN_FRAGMENTS[raw] ?? HOSTILE_CONTENT;
    const content = withheld ? null : { encoding: "utf-8" as const, text };
    return { path: label(raw), kind: "file", executable: false, withheld, content, files: [] };
  }

  /** Stores a template the request names, which the caller has checked: a followed source by link, the others copied. */
  compose({ name, sources, description }: ComposeRequest): Composed {
    const copied = sources.filter((source) => !source.follow);
    const forkedFrom = copied.map((source) => label(`${source.template}@${this.#commit}`));
    const items = sources.flatMap((source): TemplateItem[] =>
      source.follow
        ? [{ kind: "link", template: label(source.template) }]
        : (this.template(source.template)?.items ?? []),
    );
    const described = typeof description === "string" ? label(description) : null;
    const template: Template = {
      name: label(name),
      commit: this.#commit,
      description: described,
      forkedFrom,
      variables: [],
      items,
    };
    this.#summaries.push(summaryOf(template, copied.length > 0));
    this.#templates.set(name, template);
    const stored = sources.map((source) => ({ template: label(source.template), follow: source.follow }));
    return { template: template.name, commit: COMPOSED_COMMIT, description: described, sources: stored, forkedFrom };
  }

  /** The core's refusal of a copied and a followed source that set one variable or one fragment and target (ADR-017). */
  clash(sources: ComposeSource[]): StubResponse | undefined {
    return clash(this, sources);
  }

  /**
   * A description save, refused in the server's order (a malformed name, the commit, an unknown name); stored, it
   * moves the commit.
   */
  describe({ name, readAt, description }: DescriptionRequest): StubResponse {
    if (!isStorableName(name)) {
      return refusal(400, "invalid-name", `template name \`${shownOf(name)}\` is refused; nothing was written`);
    }
    if (readAt !== this.#commit) {
      const changed = `the library changed since it was read at \`${shownOf(readAt)}\` (it is now at \`${this.#commit}\`)`;
      return refusal(409, "library-changed", `${changed}; read it again, nothing was written`);
    }
    const template = this.template(name);
    const unknown = `the library has no local template \`${shownOf(name)}\`; nothing was written`;
    if (template === undefined) {
      return refusal(404, "template-not-found", unknown);
    }
    this.#commit = DESCRIBED_COMMIT;
    this.#templates.set(name, { ...template, description: label(description) });
    for (const summary of this.#summaries.filter((each) => each.name.raw === name)) {
      summary.description = label(description);
    }
    return { status: 200, body: { template: template.name, commit: this.#commit, description: label(description) } };
  }

  #flatten(template: Template): FlatEntry[] {
    return template.items.flatMap((item) => {
      if (item.kind === "fragment") {
        const { fragment, target, render } = item;
        return [{ fragment, target, mergeType: item.mergeType ?? "default", rendered: render, source: template.name }];
      }
      const linked = this.template(item.template.raw);
      return linked === undefined ? [] : this.#flatten(linked);
    });
  }

  #holdsFragment(raw: string): boolean {
    return (
      EXAMPLE_FRAGMENTS.includes(raw) ||
      this.#summaries.some((summary) =>
        this.template(summary.name.raw)?.items.some((item) => item.kind === "fragment" && item.fragment.raw === raw),
      )
    );
  }
}
