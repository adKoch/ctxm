// The stub's library: the contract's example templates and the stub's own, and the ones composed while it runs.

import type {
  Composed,
  ComposeRequest,
  FlatEntry,
  Flattened,
  Fragment,
  Template,
  TemplateItem,
  TemplateList,
  TemplateSummary,
} from "../src/lib/api/types.ts";
import type { ContractExamples } from "./examples.ts";
import { HOSTILE, HOSTILE_CONTENT, isDenylisted, label } from "./names.ts";

const COMPOSED_COMMIT = "9a8b7c6d5e4f30211a2b3c4d5e6f708192a3b4c5";
/** Fragments the contract's examples name outside any example template. */
const EXAMPLE_FRAGMENTS = ["claude/CLAUDE.md", "skills/review/SKILL.md"];

export class StubLibrary {
  readonly commit: string;
  readonly #examples: ContractExamples;
  readonly #summaries: TemplateSummary[];
  readonly #templates = new Map<string, Template>();

  constructor(examples: ContractExamples) {
    this.#examples = examples;
    const list = examples.of("listTemplates", "200", "two") as TemplateList;
    const linking = examples.of("getTemplate", "200", "linking") as Template;
    this.commit = list.commit;
    this.#summaries = [...list.templates, summaryOf(linking, false)];
    for (const raw of Object.values(HOSTILE)) {
      this.#summaries.push({ name: label(raw), description: null, madeByCopy: false, problem: null });
    }
    this.#templates.set(linking.name.raw, linking);
  }

  list(): TemplateList {
    return { commit: this.commit, templates: this.#summaries };
  }

  /** A known template, or one made up for a listed name: its own fragments and the contract's two examples. */
  template(raw: string): Template | undefined {
    const summary = this.#summaries.find((template) => template.name.raw === raw);
    if (summary === undefined) {
      return undefined;
    }
    return this.#templates.get(raw) ?? madeUp(summary);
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
      commit: this.commit,
      entries: this.#flatten(template),
      variables: template.variables,
    };
  }

  fragment(raw: string): Fragment | undefined {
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
    const content = withheld ? null : { encoding: "utf-8" as const, text: HOSTILE_CONTENT };
    return { path: label(raw), kind: "file", executable: false, withheld, content, files: [] };
  }

  /** Stores a template the request names, which the caller has checked. */
  compose({ name, join, sources }: ComposeRequest): Composed {
    const forkedFrom = join === "copy" ? sources.map((source) => label(`${source}@${this.commit}`)) : [];
    const items: TemplateItem[] =
      join === "copy"
        ? sources.flatMap((source) => this.template(source)?.items ?? [])
        : sources.map((source) => ({ kind: "link", template: label(source) }));
    const template: Template = { name: label(name), description: null, forkedFrom, variables: [], items };
    this.#summaries.push(summaryOf(template, join === "copy"));
    this.#templates.set(name, template);
    return { template: template.name, join, commit: COMPOSED_COMMIT, forkedFrom };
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

function summaryOf(template: Template, madeByCopy: boolean): TemplateSummary {
  return { name: template.name, description: template.description, madeByCopy, problem: null };
}

function madeUp(summary: TemplateSummary): Template {
  const raw = summary.name.raw;
  const fragment = (path: string, target: string, mergeType: "markdown-merge" | "replace" | null) => ({
    kind: "fragment" as const,
    fragment: label(path),
    target: label(target),
    mergeType,
    render: false,
  });
  return {
    name: summary.name,
    description: summary.description,
    forkedFrom: [],
    variables: [],
    items: [
      fragment(`${raw}/CLAUDE.md`, "CLAUDE.md", "markdown-merge"),
      fragment(`${raw}/.env`, ".env", null),
      fragment("hooks/check.sh", ".claude/hooks/check.sh", "replace"),
      fragment("skills/review", ".claude/skills/review", "replace"),
    ],
  };
}
