// What the server refuses of a template save before it stores anything, in its order: the name, content for a
// denylisted path, a library read before its commit, a taken or unknown name, then the core's plan: the variable
// names (the page's copy of the core's rule, so the two cannot differ), then the entry checks the stub repeats
// (paths, known merge type names, links, kept fragments, one content per path). Not repeated: a written path the
// library uses already, inside another written path, or shared with another template, and a merge type its target's
// format cannot use (`append` on `CLAUDE.md`, TSK-101), which only the server refuses.

import type { AuthoredEntry, AuthorRequest, Template } from "../src/lib/api/types.ts";
import { nameProblem } from "../src/lib/template-editor/variables.ts";
import { decoded } from "./author-request.ts";
import type { StubLibrary } from "./library.ts";
import { isDenylisted, refusal, type StubResponse, shownOf } from "./names.ts";
import { isStorableName } from "./template-names.ts";

/** The merge type names the stub knows: the contract's `MergeType`. */
export const MERGE_TYPES = [
  "replace",
  "skip-if-exists",
  "append",
  "prepend",
  "append-unique",
  "markdown-merge",
  "markdown-replace",
  "toml-merge",
  "toml-override",
  "json-merge",
  "json-override",
];

interface Problem {
  status: number;
  word: string;
  reason: string;
}

/** What tells `createTemplate` from `saveTemplate`, passed as a value as the server passes its core planner. */
export interface SaveKind {
  /** The status of a stored save. */
  status: 200 | 201;
  /** A taken name for a new template, an unknown one for an edit. */
  nameRefusal: (library: StubLibrary, name: string) => StubResponse | undefined;
  /** The answer's `change` when the save stores something. */
  change: "created" | "changed";
}

export const CREATING: SaveKind = { status: 201, nameRefusal: takenName, change: "created" };
export const EDITING: SaveKind = { status: 200, nameRefusal: unknownName, change: "changed" };

/** The refusal of a save of `kind`, or undefined when the stub stores it. */
export function saveRefusal(library: StubLibrary, request: AuthorRequest, kind: SaveKind): StubResponse | undefined {
  return requestRefusal(library, request) ?? kind.nameRefusal(library, request.name) ?? planRefusal(library, request);
}

/** The fragment paths a template's entries use. */
export function fragmentsOf(template: Template | undefined): string[] {
  return (template?.items ?? []).flatMap((each) => (each.kind === "fragment" ? [each.fragment.raw] : []));
}

function requestRefusal(library: StubLibrary, request: AuthorRequest): StubResponse | undefined {
  const { name, readAt, entries } = request;
  if (!isStorableName(name)) {
    return refusal(400, "invalid-name", `template name \`${shownOf(name)}\` is refused; nothing was written`);
  }
  const secret = entries.flatMap((entry) => (entry.kind === "written" ? [entry.path, entry.target] : []));
  const denied = secret.find(isDenylisted);
  if (denied !== undefined) {
    return refusal(403, "denied-path", `\`${shownOf(denied)}\` is on the denylist; use the ctxm command line for it`);
  }
  if (readAt !== library.commit) {
    const changed = `the library changed since it was read at \`${shownOf(readAt)}\` (it is now at \`${library.commit}\`)`;
    return refusal(409, "library-changed", `${changed}; read it again, nothing was written`);
  }
  return undefined;
}

function takenName(library: StubLibrary, name: string): StubResponse | undefined {
  return library.template(name) === undefined
    ? undefined
    : refusal(409, "template-exists", `template \`${shownOf(name)}\` already exists`);
}

function unknownName(library: StubLibrary, name: string): StubResponse | undefined {
  return library.template(name) !== undefined
    ? undefined
    : refusal(404, "template-not-found", `template \`${shownOf(name)}\` does not exist`);
}

/** The core's plan checks the variable names first (`check_names`), in name order, then the entries. */
function planRefusal(library: StubLibrary, request: AuthorRequest): StubResponse | undefined {
  return variableRefusal(request) ?? entryRefusal(library, request);
}

function variableRefusal({ name, variables }: AuthorRequest): StubResponse | undefined {
  const names = variables.map((variable) => variable.name).sort();
  for (const variable of names) {
    const problem = nameProblem(variable);
    if (problem !== null) {
      const reason = `template \`${shownOf(name)}\`: variable \`${shownOf(variable)}\` is refused: ${problem}`;
      return refusal(422, "library-error", reason);
    }
  }
  return undefined;
}

function entryRefusal(library: StubLibrary, { name, entries }: AuthorRequest): StubResponse | undefined {
  const used = new Set(fragmentsOf(library.template(name)));
  for (const [index, entry] of entries.entries()) {
    const problem = entryProblem(library, entry, used);
    if (problem !== undefined) {
      return refusal(problem.status, problem.word, `entry ${index + 1}: ${problem.reason}`);
    }
  }
  return contentRefusal(entries);
}

function entryProblem(library: StubLibrary, entry: AuthoredEntry, used: Set<string>): Problem | undefined {
  const unprocessable = (reason: string) => ({ status: 422, word: "library-error", reason });
  if (entry.kind === "link") {
    return library.template(entry.template) === undefined ? unprocessable("links a missing template") : undefined;
  }
  if (!isStorableName(entry.target) || (entry.kind === "written" && !isStorableName(entry.path))) {
    return unprocessable("an unsafe path");
  }
  if (entry.mergeType != null && !MERGE_TYPES.includes(entry.mergeType)) {
    return unprocessable(`unknown merge type \`${shownOf(entry.mergeType)}\``);
  }
  if (entry.kind === "kept" && !used.has(entry.fragment)) {
    const reason = `keeps the fragment \`${shownOf(entry.fragment)}\`, which the template does not use`;
    return { status: 409, word: "not-kept", reason };
  }
  return undefined;
}

/** Two entries may write one path only with the same content. */
function contentRefusal(entries: AuthoredEntry[]): StubResponse | undefined {
  const contents = new Map<string, string | undefined>();
  for (const entry of entries) {
    if (entry.kind !== "written") {
      continue;
    }
    const text = decoded(entry.content);
    if (contents.has(entry.path) && contents.get(entry.path) !== text) {
      return refusal(409, "conflicting-fragment", `the fragment \`${shownOf(entry.path)}\` is given two contents`);
    }
    contents.set(entry.path, text);
  }
  return undefined;
}
