// The template editor's save as the server reads it (createTemplate, saveTemplate): closed objects, every field of
// its type, a variable named once; and the code marks the core gives a file (`apply::risks_of`, ADR-008 section 2).

import type { AuthoredEntry, AuthorRequest, Content, Mark } from "../src/lib/api/types.ts";

const ENTRY_FIELDS: Record<string, Record<string, string>> = {
  link: { kind: "string", template: "string" },
  written: {
    kind: "string",
    path: "string",
    content: "object",
    executable: "boolean",
    target: "string",
    mergeType: "merge-type",
    render: "boolean",
  },
  kept: { kind: "string", fragment: "string", target: "string", mergeType: "merge-type", render: "boolean" },
};
/** Fields a request may leave out. */
const OPTIONAL = ["mergeType", "description"];

/** The request, when the server would read it; undefined for its `400 bad-request`. */
export function parseAuthorRequest(body: string | null): AuthorRequest | undefined {
  const parsed = parseJson(body);
  const fields = {
    name: "string",
    readAt: "string",
    description: "description",
    variables: "object",
    entries: "object",
  };
  if (!isClosed(parsed, fields)) {
    return undefined;
  }
  const { variables, entries } = parsed as Record<string, unknown>;
  const valid = isVariableList(variables) && Array.isArray(entries) && entries.every(isEntry);
  return valid ? (parsed as unknown as AuthorRequest) : undefined;
}

/** The bytes of written content, as the server decodes it; undefined for base64 that does not decode. */
export function decoded(content: Content): string | undefined {
  if (content.encoding === "utf-8") {
    return content.text;
  }
  try {
    return atob(content.text);
  } catch {
    return undefined;
  }
}

/** Why a file the entry writes at `target` can run code, in the core's order. */
export function marksOf(target: string, text: string, executable: boolean): Mark[] {
  const segments = target.toLowerCase().split("/");
  const name = segments.at(-1) ?? "";
  const checks: [boolean, Mark][] = [
    [executable, "executable"],
    [name === ".envrc", "envrc"],
    [name === ".mcp.json", "mcp-servers"],
    [segments.at(-2) === ".claude" && ["settings.json", "settings.local.json"].includes(name), "claude-settings"],
    [text.replace(/^\uFEFF/, "").startsWith("#!"), "script"],
    [segments.slice(0, -1).includes(".git"), "git-folder"],
  ];
  return checks.filter(([applies]) => applies).map(([, mark]) => mark);
}

function isVariableList(variables: unknown): boolean {
  if (!Array.isArray(variables) || !variables.every((each) => isClosed(each, { name: "string", value: "string" }))) {
    return false;
  }
  const names = variables.map((variable: { name: string }) => variable.name);
  return new Set(names).size === names.length;
}

function isEntry(entry: unknown): entry is AuthoredEntry {
  const kind = (entry as { kind?: unknown } | null)?.kind;
  const fields = typeof kind === "string" ? ENTRY_FIELDS[kind] : undefined;
  if (fields === undefined || !isClosed(entry, fields)) {
    return false;
  }
  const content = (entry as { content?: unknown }).content;
  if (kind !== "written") {
    return true;
  }
  const encoding = (content as { encoding?: unknown } | null)?.encoding;
  const valid =
    isClosed(content, { encoding: "string", text: "string" }) && ["utf-8", "base64"].includes(`${encoding}`);
  return valid && decoded(content as Content) !== undefined;
}

/** An object with no field outside `fields`, each of its type; only the optional ones may be missing. */
function isClosed(value: unknown, fields: Record<string, string>): boolean {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    return false;
  }
  const record = value as Record<string, unknown>;
  const known = Object.keys(record).every((field) => field in fields);
  return known && Object.entries(fields).every(([field, type]) => hasType(record[field], field, type));
}

function hasType(value: unknown, field: string, type: string): boolean {
  if (value === undefined) {
    return OPTIONAL.includes(field);
  }
  if (type === "merge-type" || type === "description") {
    return value === null || typeof value === "string";
  }
  return typeof value === type && value !== null;
}

function parseJson(body: string | null): unknown {
  try {
    return JSON.parse(body ?? "");
  } catch {
    return undefined;
  }
}
