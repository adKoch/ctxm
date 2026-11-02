// What the server refuses of a template save before it stores anything, in its order: the name, content for a
// denylisted path, a library read before its commit, a taken or unknown name, then the core's entry checks the stub
// repeats (paths, merge types, links, kept fragments, one content per path). Not repeated: a written path the
// library uses already, inside another written path, or shared with another template.

import type { AuthoredEntry, AuthorRequest, Template } from "../src/lib/api/types.ts";
import { decoded } from "./author-request.ts";
import type { StubLibrary } from "./library.ts";
import { isDenylisted, refusal, type StubResponse, shownOf } from "./names.ts";
import { isStorableName } from "./template-names.ts";

const MERGE_TYPES = [
  "replace",
  "skip-if-exists",
  "append",
  "prepend",
  "append-unique",
  "markdown-merge",
  "markdown-replace",
  "toml-merge",
  "toml-override",
];

interface Problem {
  status: number;
  word: string;
  reason: string;
}

/** The refusal of `createTemplate` (`created`) or `saveTemplate`, or undefined when the stub stores it. */
export function saveRefusal(library: StubLibrary, request: AuthorRequest, created: boolean): StubResponse | undefined {
  return requestRefusal(library, request, created) ?? entryRefusal(library, request);
}

/** The fragment paths a template's entries use. */
export function fragmentsOf(template: Template | undefined): string[] {
  return (template?.items ?? []).flatMap((each) => (each.kind === "fragment" ? [each.fragment.raw] : []));
}

function requestRefusal(library: StubLibrary, request: AuthorRequest, created: boolean): StubResponse | undefined {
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
  return nameRefusal(library, name, created);
}

function nameRefusal(library: StubLibrary, name: string, created: boolean): StubResponse | undefined {
  const exists = library.template(name) !== undefined;
  if (created && exists) {
    return refusal(409, "template-exists", `template \`${shownOf(name)}\` already exists`);
  }
  return created || exists
    ? undefined
    : refusal(404, "template-not-found", `template \`${shownOf(name)}\` does not exist`);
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
