// The stub's library: the contract's example templates and the stub's own, and the ones composed while it runs.

import type {
  Composed,
  ComposeRequest,
  ComposeSource,
  DescriptionRequest,
  FlatEntry,
  Flattened,
  Fragment,
  MergeType,
  Template,
  TemplateItem,
  TemplateList,
  TemplateSummary,
} from "../src/lib/api/types.ts";
import { type ContractExamples, HOSTILE_MARKDOWN, MARKDOWN_FILE } from "./examples.ts";
import { HOSTILE, HOSTILE_CONTENT, isDenylisted, label, refusal, type StubResponse, shownOf } from "./names.ts";

const COMPOSED_COMMIT = "9a8b7c6d5e4f30211a2b3c4d5e6f708192a3b4c5";
/** The library's commit after a description save. */
const DESCRIBED_COMMIT = "0b1c2d3e4f5061728394a5b6c7d8e9f0a1b2c3d4";
/** Fragments the contract's examples name outside any example template. */
const EXAMPLE_FRAGMENTS = ["claude/CLAUDE.md", "skills/review/SKILL.md"];
/** The stub's template of the Markdown samples, so Preview can be seen on the dev server (TSK-071). */
const MARKDOWN_TEMPLATE = "markdown";
/** What its fragments hold; every other file fragment holds `HOSTILE_CONTENT`. */
const MARKDOWN_FRAGMENTS: Record<string, string> = {
  "markdown/RULES.md": MARKDOWN_FILE,
  "markdown/HOSTILE.md": HOSTILE_MARKDOWN,
};

export class StubLibrary {
  #commit: string;
  readonly #examples: ContractExamples;
  readonly #summaries: TemplateSummary[];
  readonly #templates = new Map<string, Template>();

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
    for (const copied of sources.filter((source) => !source.follow)) {
      for (const followed of sources.filter((source) => source.follow)) {
        const found = this.#clashOf(copied.template, followed.template);
        if (found !== undefined) {
          const both = `copied source \`${shownOf(copied.template)}\` and followed source \`${shownOf(followed.template)}\``;
          return refusal(409, found.word, `${both} ${found.what}`);
        }
      }
    }
    return undefined;
  }

  #clashOf(copied: string, followed: string): { word: string; what: string } | undefined {
    const [mine, theirs] = [this.template(copied), this.template(followed)];
    const named = new Set(theirs?.variables.map((variable) => variable.name.raw));
    const variable = mine?.variables.find((each) => named.has(each.name.raw));
    if (variable !== undefined) {
      return { word: "variable-clash", what: `both set the variable \`${variable.name.shown}\`` };
    }
    const used = new Set(this.preview(followed)?.entries.map(entryKey));
    const entry = this.preview(copied)?.entries.find((each) => used.has(entryKey(each)));
    const what = entry && `both use the fragment \`${entry.fragment.shown}\` for the target \`${entry.target.shown}\``;
    return what === undefined ? undefined : { word: "entry-clash", what };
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

function summaryOf(template: Template, madeByCopy: boolean): TemplateSummary {
  return { name: template.name, description: template.description, madeByCopy, problem: null };
}

function madeUp(summary: TemplateSummary): Template {
  const raw = summary.name.raw;
  const items = [
    fragmentItem(`${raw}/CLAUDE.md`, "CLAUDE.md", "markdown-merge"),
    fragmentItem(`${raw}/.env`, ".env", null),
    fragmentItem("hooks/check.sh", ".claude/hooks/check.sh", "replace"),
    fragmentItem("skills/review", ".claude/skills/review", "replace"),
  ];
  return { name: summary.name, commit: "", description: summary.description, forkedFrom: [], variables: [], items };
}

/** The core's `check_storable`: relative, canonical, no `..`, no `.git` segment, no backslash or hidden character. */
function isStorableName(name: string): boolean {
  if (name === "" || /^(\/|[A-Za-z]:)/.test(name) || name.includes("\\") || /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u.test(name)) {
    return false;
  }
  // A trailing dot refuses `.` and `..` too.
  const refused = (segment: string) => segment === "" || /[. ]$/.test(segment);
  return !name.split("/").some(refused) && !hasGitSegment(name);
}

/**
 * The server's refusal of a read or preview of a name with a `.git` segment (`check_storable`). Only that rule: the
 * stub's hostile names (RLO, ZWSP) stay readable, as the tests that show them need.
 */
export function gitNameRefusal(name: string): StubResponse | undefined {
  if (!hasGitSegment(name)) {
    return undefined;
  }
  const problem = "a path segment is `.git`, which git keeps for itself";
  return refusal(400, "invalid-name", `template name \`${shownOf(name)}\` is refused: ${problem}`);
}

function hasGitSegment(name: string): boolean {
  return name.split("/").some((segment) => segment.toLowerCase() === ".git");
}

function markdownSamples(): Template {
  const description = label("The Markdown preview's samples: a file with every block, and a hostile one.");
  const items = [
    fragmentItem("markdown/RULES.md", "RULES.md", "markdown-merge"),
    fragmentItem("markdown/HOSTILE.md", "docs/HOSTILE.md", "replace"),
  ];
  return { name: label(MARKDOWN_TEMPLATE), commit: "", description, forkedFrom: [], variables: [], items };
}

function entryKey(entry: FlatEntry): string {
  return JSON.stringify([entry.fragment.raw, entry.target.raw]);
}

function fragmentItem(path: string, target: string, mergeType: MergeType | null): TemplateItem {
  return { kind: "fragment", fragment: label(path), target: label(target), mergeType, render: false };
}
