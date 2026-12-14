// The template editor's draft (REQ-004 §2.1–2.3, ADR-019): the whole template as the page holds it while it is
// written, and the request a check or a save sends of it. A file the page cannot write back (withheld, binary or a
// directory) is sent as `kept`; so is one left as it was read. A changed file kept outside the template's own folder
// is written into it, and the original stays where it is (ADR-019 §1).

import type {
  AuthoredEntry,
  AuthorRequest,
  EditableEntry,
  EditableTemplate,
  Label,
  Mark,
  MergeType,
} from "../api/types";
import { type DraftVariable, draftVariable } from "./variables";

/** The merge types a file can take; `null` is the target's default. */
export const MERGE_TYPES: readonly MergeType[] = [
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

/** Why a file's content cannot be written here: it is sent back as it is stored. */
export type KeptBecause = "withheld" | "binary" | "directory";

/** A file of the draft. `stored`: the fragment it was read from, with its path and text as read; none for a new one. */
export interface DraftFile {
  id: number;
  kind: "file";
  path: string;
  target: string;
  mergeType: MergeType | null;
  render: boolean;
  text: string;
  executable: boolean;
  stored: { fragment: Label; path: string; text: string } | null;
  kept: KeptBecause | null;
  marks: Mark[];
}

/** What a field of a file changes. */
export type FileChange = Partial<Pick<DraftFile, "path" | "target" | "mergeType" | "render" | "text">>;

/** The merge type a choice names; the empty choice is the target's default. */
export function mergeTypeOf(choice: string): MergeType | null {
  return MERGE_TYPES.find((mergeType) => mergeType === choice) ?? null;
}

export interface DraftLink {
  id: number;
  kind: "link";
  template: Label;
}

export type DraftEntry = DraftFile | DraftLink;

export interface Draft {
  name: string;
  description: string;
  /** The commit read: a save sends it as `readAt`, and a save moves it on. */
  readAt: string;
  variables: DraftVariable[];
  entries: DraftEntry[];
}

let lastId = 0;

/** A new empty file. */
export function newFile(): DraftFile {
  lastId += 1;
  const base = { path: "", target: "", mergeType: null, render: false, text: "", executable: false };
  return { id: lastId, kind: "file", ...base, stored: null, kept: null, marks: [] };
}

/** The draft of a template not written yet, read at `commit`. */
export function emptyDraft(commit: string): Draft {
  return { name: "", description: "", readAt: commit, variables: [], entries: [] };
}

/** The draft of a stored template, as `getTemplateForEditing` read it. */
export function draftOf(template: EditableTemplate): Draft {
  return {
    name: template.name.raw,
    description: template.description?.raw ?? "",
    readAt: template.commit,
    variables: template.variables.map((variable) => draftVariable(variable.name.raw, variable.value.raw)),
    entries: template.entries.map(draftEntryOf),
  };
}

type StoredFile = Exclude<EditableEntry, { kind: "link" }>;

function draftEntryOf(entry: EditableEntry): DraftEntry {
  lastId += 1;
  return entry.kind === "link" ? { id: lastId, kind: "link", template: entry.template } : fileOf(entry, lastId);
}

function fileOf(entry: StoredFile, id: number): DraftFile {
  const text = entry.kind === "file" && entry.content?.encoding === "utf-8" ? entry.content.text : "";
  const path = entry.ownPath?.raw ?? "";
  return {
    id,
    kind: "file",
    path,
    target: entry.target.raw,
    mergeType: entry.mergeType,
    render: entry.render,
    text,
    executable: entry.kind === "file" && entry.executable,
    stored: { fragment: entry.fragment, path, text },
    kept: keptBecause(entry),
    marks: entry.marks,
  };
}

function keptBecause(entry: StoredFile): KeptBecause | null {
  if (entry.kind === "directory") {
    return "directory";
  }
  if (entry.withheld) {
    return "withheld";
  }
  return entry.content?.encoding === "utf-8" ? null : "binary";
}

/** The request a check or a save sends: the whole template after the save. A blank description is none. */
export function requestOf(draft: Draft): AuthorRequest {
  const described = draft.description.trim() !== "";
  return {
    name: draft.name,
    readAt: draft.readAt,
    ...(described ? { description: draft.description } : {}),
    variables: draft.variables.map(({ name, value }) => ({ name, value })),
    entries: draft.entries.map(authoredEntryOf),
  };
}

/** What a save would send, as one text: two drafts that send the same are the same template. */
export function sentTextOf(draft: Draft): string {
  return JSON.stringify(requestOf(draft));
}

/** Whether a target path contains a format-2 template expression (`{{` or `}}`), so it is not a literal filename. */
export function hasTemplateExpression(target: string): boolean {
  return target.includes("{{") || target.includes("}}");
}

function authoredEntryOf(entry: DraftEntry): AuthoredEntry {
  if (entry.kind === "link") {
    return { kind: "link", template: entry.template.raw };
  }
  const placement = { target: entry.target, mergeType: entry.mergeType, render: entry.render };
  if (entry.stored !== null && (entry.kept !== null || isAsRead(entry))) {
    return { kind: "kept", fragment: entry.stored.fragment.raw, ...placement };
  }
  const path = defaultFragmentPath(entry);
  const content = { encoding: "utf-8" as const, text: entry.text };
  return { kind: "written", path, content, executable: entry.executable, ...placement };
}

function defaultFragmentPath(entry: DraftFile): string {
  if (entry.path.trim() !== "") {
    return entry.path;
  }
  return hasTemplateExpression(entry.target) ? "" : entry.target;
}

function isAsRead(file: DraftFile): boolean {
  return file.path === file.stored?.path && file.text === file.stored.text;
}
