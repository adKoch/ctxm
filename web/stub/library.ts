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
import { lineageOf } from "./lineage.ts";
import { HOSTILE, HOSTILE_CONTENT, isDenylisted, label, refusal, type StubResponse, shownOf } from "./names.ts";
import {
  EXAMPLE_FRAGMENTS,
  MARKDOWN_FRAGMENTS,
  MARKDOWN_TEMPLATE,
  madeUp,
  markdownSamples,
  plainSummary,
  storedTemplate,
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
    const format2 = examples.of("getTemplate", "200", "format2") as Template;
    this.#commit = list.commit;
    this.#summaries = [
      ...list.templates,
      summaryOf(linking, false),
      summaryOf(format2, false),
      ...Object.values(HOSTILE).map(plainSummary),
    ];
    this.#templates.set(linking.name.raw, linking);
    this.#templates.set(format2.name.raw, format2);
    const markdown = markdownSamples();
    this.#summaries.push(summaryOf(markdown, false));
    this.#templates.set(MARKDOWN_TEMPLATE, markdown);
  }

  list(): TemplateList {
    const templates = this.#summaries.map((each) => ({
      ...each,
      lineage: this.template(each.name.raw)?.lineage ?? null,
    }));
    return { commit: this.#commit, templates };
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

  /** A template deleted outside ctxm, as `rm -r` would: no longer listed or read, so a link to it is a missing one. */
  deleteOnDisk(raw: string): void {
    const at = this.#summaries.findIndex((each) => each.name.raw === raw);
    this.#summaries.splice(at, at < 0 ? 0 : 1);
    this.#templates.delete(raw);
  }

  /**
   * A known template, or one made up for a listed name, with what it inherits from: walked over the stub's templates
   * for one it holds, as listed for a made-up one.
   */
  template(raw: string): Template | undefined {
    const found = this.#read(raw);
    if (found === undefined) {
      return undefined;
    }
    const lineage = this.#templates.has(raw) ? lineageOf(found, (name) => this.#read(name)) : found.lineage;
    return { ...found, commit: this.#commit, lineage };
  }

  /** One the stub holds, or made up for a listed name: its own fragments and the contract's two examples. */
  #read(raw: string): Template | undefined {
    const summary = this.#summaries.find((template) => template.name.raw === raw);
    return summary && (this.#templates.get(raw) ?? madeUp(summary));
  }

  preview(raw: string, presets: string[] = []): Flattened | undefined {
    if (raw === "rust" && presets.length === 0) {
      return this.#examples.of("previewTemplate", "200", "rust") as Flattened;
    }
    if (raw === "agent" && presets.length === 1 && presets[0] === "claude") {
      return this.#examples.of("previewTemplate", "200", "withPresets") as Flattened;
    }
    const found = this.template(raw);
    if (found === undefined) {
      return undefined;
    }
    const values = resolvedVariables(found, presets);
    const entries = this.#flatten(found).map((entry) => renderEntry(entry, found.format === 2, values));
    return {
      template: found.name,
      commit: this.#commit,
      presets: presets.map(label),
      entries,
      variables: found.variables,
      version: null,
    };
  }

  /** Unknown preset name for `raw`, or undefined when every preset exists on the template. */
  unknownPreset(raw: string, presets: string[]): string | undefined {
    const found = this.template(raw);
    if (found === undefined) {
      return undefined;
    }
    const known = new Set(found.presets.map((preset) => preset.name.raw));
    return presets.find((name) => !known.has(name));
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
    const template = storedTemplate(name, { description: described, forkedFrom, items });
    this.#summaries.push(summaryOf(template, copied.length > 0));
    this.#templates.set(name, template);
    const stored = sources.map((source) => ({ template: label(source.template), follow: source.follow }));
    return { template: template.name, commit: COMPOSED_COMMIT, description: described, sources: stored, forkedFrom };
  }

  /** The core's refusal of a copied and a followed source that set one variable or one fragment and target (ADR-017). */
  clash(sources: ComposeSource[]): StubResponse | undefined {
    return clash(this, sources);
  }

  /** A description save, refused in the server's order (a malformed name, the commit, an unknown name); moves the commit. */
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
        return [
          {
            fragment,
            target,
            mergeType: item.mergeType ?? "default",
            rendered: render,
            unrendered: false,
            source: template.name,
          },
        ];
      }
      const linked = this.#read(item.template.raw);
      return linked === undefined ? [] : this.#flatten(linked);
    });
  }

  #holdsFragment(raw: string): boolean {
    return (
      EXAMPLE_FRAGMENTS.includes(raw) ||
      this.#summaries.some((summary) =>
        this.#read(summary.name.raw)?.items.some((item) => item.kind === "fragment" && item.fragment.raw === raw),
      )
    );
  }
}

function resolvedVariables(template: Template, presets: string[]): Map<string, string> {
  const values = new Map(template.variables.map((variable) => [variable.name.raw, variable.value.raw]));
  for (const name of presets) {
    const preset = template.presets.find((item) => item.name.raw === name);
    for (const variable of preset?.variables ?? []) {
      values.set(variable.name.raw, variable.value.raw);
    }
  }
  return values;
}

function renderEntry(entry: FlatEntry, rendersTargets: boolean, values: Map<string, string>): FlatEntry {
  if (!rendersTargets || !entry.target.raw.includes("{{")) {
    return entry;
  }
  let missing = false;
  const rendered = entry.target.raw.replace(/\{\{\s*([A-Za-z0-9_.]+)\s*\}\}/g, (whole, key: string) => {
    const value = values.get(key);
    if (value === undefined) {
      missing = true;
      return whole;
    }
    return value;
  });
  return missing ? { ...entry, unrendered: true } : { ...entry, target: label(rendered), unrendered: false };
}
