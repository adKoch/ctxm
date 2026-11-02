// The template editor's side of the API contract, docs/api/openapi.yaml (components/schemas): getTemplateForEditing,
// createTemplate, saveTemplate (REQ-004, ADR-019). Re-exported by `types.ts`.

import type { Mark } from "./project-types";
import type { Content, Label, LinkItem, MergeType, Variable } from "./types";

/** Where a fragment entry lands, how it merges and why its files can run code (ADR-008 section 2). */
export interface Placement {
  fragment: Label;
  /** The path below the template's own folder: a `written` entry's `path`; null for a fragment kept elsewhere. */
  ownPath: Label | null;
  target: Label;
  mergeType: MergeType | null;
  render: boolean;
  marks: Mark[];
}

/** A file fragment with its content; withheld (null) when its path or target is denylisted. */
export interface EditableFile extends Placement {
  kind: "file";
  executable: boolean;
  withheld: boolean;
  content: Content | null;
}

/** A directory fragment (a skill), listed by its files; an edit can only keep it. */
export interface EditableDirectory extends Placement {
  kind: "directory";
  files: Label[];
}

export type EditableEntry = LinkItem | EditableFile | EditableDirectory;

export interface EditableTemplate {
  name: Label;
  /** The library commit read: `readAt` of a save. */
  commit: string;
  description: Label | null;
  variables: Variable[];
  entries: EditableEntry[];
}

export interface AuthoredLink {
  kind: "link";
  /** A Label's `raw`. */
  template: string;
}

/** Content the author wrote, stored at `local/fragments/<name>/<path>` (ADR-019 section 1). */
export interface WrittenEntry {
  kind: "written";
  path: string;
  content: Content;
  executable: boolean;
  target: string;
  mergeType?: string | null;
  render: boolean;
}

/** A fragment the edited template already uses (its `fragment.raw`), left where and as it is. */
export interface KeptEntry {
  kind: "kept";
  fragment: string;
  target: string;
  mergeType?: string | null;
  render: boolean;
}

export type AuthoredEntry = AuthoredLink | WrittenEntry | KeptEntry;

/** The whole template after the save; an entry not listed is dropped. */
export interface AuthorRequest {
  name: string;
  /** The commit read: `getTemplateForEditing`'s, or for a new template `getLibrary`'s. */
  readAt: string;
  description?: string | null;
  variables: { name: string; value: string }[];
  entries: AuthoredEntry[];
}

export interface StoredFragment extends Placement {
  kind: "fragment";
}

export interface Authored {
  template: Label;
  commit: string;
  /** `unchanged`: the template was sent back as it was and nothing was written. */
  change: "created" | "changed" | "unchanged";
  entries: (LinkItem | StoredFragment)[];
  codeRunningEntries: number;
  /** Fragment files created or changed, relative to the fragments folder. */
  written: Label[];
  removed: Label[];
}

/** `checkTemplate`'s answer: what the save would store, at the commit checked; nothing was written. */
export type CheckedTemplate = Authored;

/** The save a draft is checked for: `new` as `createTemplate`, `edit` as `saveTemplate`. */
export type CheckedSave = "new" | "edit";
