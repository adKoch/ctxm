// The API contract, docs/api/openapi.yaml (components/schemas): the shared schemas and the library side here, the
// project side in `project-types.ts`. Field names and fixed words are the contract's; keep them in step with it.

export type * from "./project-types";

/** Text from a template or library: display `shown` only, send `raw` back only (ADR-014 section 4). */
export interface Label {
  raw: string;
  shown: string;
}

/** Raw bytes for the editor: never escaped, never rendered as HTML. */
export interface Content {
  encoding: "utf-8" | "base64";
  text: string;
}

export type MergeType =
  | "replace"
  | "skip-if-exists"
  | "append"
  | "prepend"
  | "append-unique"
  | "markdown-merge"
  | "markdown-replace"
  | "toml-merge"
  | "toml-override";

export interface CliExit {
  code: 0 | 1 | 2 | 3;
  meaning: "success" | "error" | "conflicts-left" | "aborted";
}

/** An error response; `message` is already escaped and shown as it is. */
export interface ErrorBody {
  error: string;
  message: string;
  cli: CliExit;
}

export interface Library {
  origin: "environment" | "config" | "default";
  path: Label;
  commit: string;
}

export interface TemplateSummary {
  name: Label;
  description: Label | null;
  madeByCopy: boolean;
  problem: string | null;
}

export interface TemplateList {
  commit: string;
  templates: TemplateSummary[];
}

export interface Variable {
  name: Label;
  value: Label;
}

export interface LinkItem {
  kind: "link";
  template: Label;
}

export interface FragmentItem {
  kind: "fragment";
  fragment: Label;
  target: Label;
  mergeType: MergeType | null;
  render: boolean;
}

export type TemplateItem = LinkItem | FragmentItem;

export interface Template {
  name: Label;
  description: Label | null;
  forkedFrom: Label[];
  variables: Variable[];
  items: TemplateItem[];
}

export interface FlatEntry {
  fragment: Label;
  target: Label;
  mergeType: MergeType | "default";
  rendered: boolean;
  source: Label;
}

export interface Flattened {
  template: Label;
  commit: string;
  entries: FlatEntry[];
  variables: Variable[];
}

export type Join = "link" | "copy";

export interface ComposeRequest {
  name: string;
  join: Join;
  sources: string[];
}

export interface Composed {
  template: Label;
  join: Join;
  commit: string;
  forkedFrom: Label[];
}

export interface Fragment {
  path: Label;
  kind: "file" | "directory";
  executable: boolean;
  withheld: boolean;
  content: Content | null;
  files: Label[];
}
