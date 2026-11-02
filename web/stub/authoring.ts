// The template editor's operations on the stub's library (getTemplateForEditing, createTemplate, saveTemplate):
// read with contents and marks, refused in the server's order, stored as one commit that moves the library on.

import type {
  Authored,
  AuthoredEntry,
  AuthorRequest,
  EditableEntry,
  Fragment,
  Label,
  MergeType,
  Placement,
  Template,
  TemplateItem,
} from "../src/lib/api/types.ts";
import { fragmentsOf, type SaveKind, saveRefusal } from "./author-checks.ts";
import { marksOf, parseAuthorRequest } from "./author-request.ts";
import type { StubLibrary } from "./library.ts";
import { isDenylisted, label, refusal, type StubResponse, shownOf } from "./names.ts";

export class StubAuthoring {
  readonly #library: StubLibrary;
  #saves = 0;

  constructor(library: StubLibrary) {
    this.#library = library;
  }

  read(name: string): StubResponse {
    const template = this.#library.template(name);
    if (template === undefined) {
      return refusal(404, "template-not-found", `template \`${shownOf(name)}\` does not exist`);
    }
    const { description, variables } = template;
    const entries = template.items.map((item) => this.#editable(name, item));
    return {
      status: 200,
      body: { name: template.name, commit: this.#library.commit, description, variables, entries },
    };
  }

  /** A save of `kind` (`CREATING`, `EDITING`), refused as the server refuses, in its order. */
  save(body: string | null, kind: SaveKind): StubResponse {
    const request = parseAuthorRequest(body);
    if (request === undefined) {
      return refusal(400, "bad-request", "the request body is not a template save");
    }
    const refused = saveRefusal(this.#library, request, kind);
    return refused ?? { status: kind.status, body: this.#store(request, kind) };
  }

  #editable(name: string, item: TemplateItem): EditableEntry {
    if (item.kind === "link") {
      return item;
    }
    const placement: Placement = {
      fragment: item.fragment,
      ownPath: ownPath(name, item.fragment.raw),
      target: item.target,
      mergeType: item.mergeType,
      render: item.render,
      marks: [],
    };
    const fragment = this.#library.fragment(item.fragment.raw);
    if (fragment?.kind === "directory") {
      return { ...placement, kind: "directory", files: fragment.files };
    }
    const text = fragment?.content?.text ?? "";
    const withheld = isDenylisted(item.fragment.raw) || isDenylisted(item.target.raw);
    const executable = fragment?.executable ?? false;
    const marks = marksOf(item.target.raw, text, executable);
    return {
      ...placement,
      marks,
      kind: "file",
      executable,
      withheld,
      content: withheld ? null : (fragment?.content ?? null),
    };
  }

  /** Stores the save as one commit; a template sent back as it is stays at the current commit (`unchanged`). */
  #store(request: AuthorRequest, kind: SaveKind): Authored {
    const planned = this.#planned(request, kind);
    if (planned.change !== "unchanged") {
      this.#commit(planned);
    }
    return this.#answer(planned);
  }

  /** What the save changes, worked out against the library as it is: nothing is stored yet. */
  #planned(request: AuthorRequest, kind: SaveKind): PlannedSave {
    const before = this.#library.template(request.name);
    const template = templateOf(request, before?.forkedFrom ?? []);
    const written = request.entries.flatMap((entry) =>
      entry.kind === "written" ? [writtenFragment(request.name, entry)] : [],
    );
    const changed = written.filter(
      (fragment) => JSON.stringify(fragment) !== JSON.stringify(this.#library.fragment(fragment.path.raw)),
    );
    const same = changed.length === 0 && sameTemplate(before, template);
    const kept = new Set(fragmentsOf(template));
    const removed = fragmentsOf(before).filter((path) => ownPath(request.name, path) !== null && !kept.has(path));
    return { template, changed, removed, change: same ? "unchanged" : kind.change };
  }

  #commit({ template, changed }: PlannedSave): void {
    this.#saves += 1;
    this.#library.store(template, this.#saves.toString(16).padStart(40, "c"));
    for (const fragment of changed) {
      this.#library.written.set(fragment.path.raw, fragment);
    }
  }

  #answer({ template, changed, removed, change }: PlannedSave): Authored {
    const entries = template.items.map((each) => this.#editable(template.name.raw, each));
    const stored = entries.map((entry) => (entry.kind === "link" ? entry : storedFragment(entry)));
    const codeRunningEntries = stored.filter((entry) => entry.kind === "fragment" && entry.marks.length > 0).length;
    const files = { written: changed.map((fragment) => fragment.path), removed: removed.map(label) };
    return {
      template: template.name,
      commit: this.#library.commit,
      change,
      entries: stored,
      codeRunningEntries,
      ...files,
    };
  }
}

/** A save worked out but not stored: the template after it, the fragment files it changes and removes. */
interface PlannedSave {
  template: Template;
  changed: Fragment[];
  removed: string[];
  change: Authored["change"];
}

function writtenFragment(template: string, entry: AuthoredEntry & { kind: "written" }): Fragment {
  const path = label(`${template}/${entry.path}`);
  return { path, kind: "file", executable: entry.executable, withheld: false, content: entry.content, files: [] };
}

function templateOf(request: AuthorRequest, forkedFrom: Label[]): Template {
  const description = typeof request.description === "string" ? label(request.description) : null;
  const variables = [...request.variables]
    .sort((one, other) => (one.name < other.name ? -1 : 1))
    .map((variable) => ({ name: label(variable.name), value: label(variable.value) }));
  const items = request.entries.map((entry) => item(request.name, entry));
  return { name: label(request.name), commit: "", description, forkedFrom, variables, items };
}

function sameTemplate(before: Template | undefined, after: Template): boolean {
  const meaning = (template: Template | undefined) =>
    JSON.stringify([template?.description ?? null, template?.variables, template?.items]);
  return meaning(before) === meaning(after);
}

function item(template: string, entry: AuthoredEntry): TemplateItem {
  if (entry.kind === "link") {
    return { kind: "link", template: label(entry.template) };
  }
  const fragment = entry.kind === "written" ? `${template}/${entry.path}` : entry.fragment;
  const mergeType = (entry.mergeType ?? null) as MergeType | null;
  return { kind: "fragment", fragment: label(fragment), target: label(entry.target), mergeType, render: entry.render };
}

function storedFragment({ fragment, ownPath, target, mergeType, render, marks }: Placement) {
  return { kind: "fragment" as const, fragment, ownPath, target, mergeType, render, marks };
}

function ownPath(template: string, fragment: string) {
  const below = fragment.startsWith(`${template}/`) ? fragment.slice(template.length + 1) : "";
  return below === "" ? null : label(below);
}
