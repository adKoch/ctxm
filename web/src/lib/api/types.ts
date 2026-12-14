// The API contract's schemas (docs/api/openapi.yaml), field names and fixed words as it has them: the shared ones and
// the library side here; the template editor's, a plan's clashes, the project side and the versions re-exported below.

export type * from "./author-types";
export type * from "./clash-types";
export type * from "./project-types";
export type * from "./version-types";

import type { Version } from "./version-types";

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
  | "toml-override"
  | "json-merge"
  | "json-override";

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
  /** Null when its `template.toml` cannot be read. */
  lineage: Lineage | null;
}

export interface TemplateList {
  commit: string;
  templates: TemplateSummary[];
}

/**
 * What a template inherits from (REQ-006): its direct links in order, then the templates reached through them, then
 * its `forked-from` sources. A template reached both ways is listed once, as direct.
 */
export interface Lineage {
  ancestors: Ancestor[];
  /** The first broken link or cycle met, escaped; never a refusal of the answer. */
  problem: string | null;
}

export type Ancestor = DirectAncestor | IndirectAncestor | ForkedAncestor;

export interface DirectAncestor {
  kind: "direct";
  template: Label;
  inLibrary: boolean;
}

export interface IndirectAncestor {
  kind: "indirect";
  template: Label;
  /** The template whose link reaches it first. */
  via: Label;
  inLibrary: boolean;
}

export interface ForkedAncestor {
  kind: "forked";
  template: Label;
  /** After the last `@` of the `forked-from` entry; null without one. */
  commit: Label | null;
  inLibrary: boolean;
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

export type PresetSource = "library" | "template";

export interface PresetSummary {
  name: Label;
  description: Label | null;
  source: PresetSource;
  variables: Variable[];
}

export interface Template {
  name: Label;
  /** The library commit read, at a version the release's: `readAt` of a description save. */
  commit: string;
  /** Manifest format version (1: literal targets, 2: rendered targets and presets). */
  format: 1 | 2;
  /** The version read; null for the template as the library holds it now. */
  version: Version | null;
  description: Label | null;
  forkedFrom: Label[];
  variables: Variable[];
  /** Every preset available to the template, sorted by name (template-local overrides library). */
  presets: PresetSummary[];
  items: TemplateItem[];
  lineage: Lineage;
}

export interface FlatEntry {
  fragment: Label;
  target: Label;
  mergeType: MergeType | "default";
  rendered: boolean;
  /** True when a format-2 target expression referenced an unfilled variable and stayed raw. */
  unrendered: boolean;
  source: Label;
}

export interface Flattened {
  template: Label;
  commit: string;
  /** The version read; null for the template as the library holds it now. */
  version: Version | null;
  /** Ordered preset names applied to this preview; empty when none. */
  presets: Label[];
  entries: FlatEntry[];
  variables: Variable[];
}

/** One source of a composed template: followed (joined by link, ADR-017) or copied. `template` is a Label's `raw`. */
export interface ComposeSource {
  template: string;
  follow: boolean;
}

export interface ComposeRequest {
  name: string;
  sources: ComposeSource[];
  /** Markdown, stored as given; none when absent or null. */
  description?: string | null;
}

export interface ComposedSource {
  template: Label;
  follow: boolean;
}

export interface Composed {
  template: Label;
  commit: string;
  description: Label | null;
  sources: ComposedSource[];
  /** `<template>@<commit>` per copied source, in order. */
  forkedFrom: Label[];
}

export interface DescriptionRequest {
  /** The local template's `raw` name. */
  name: string;
  /** The `commit` of the `getTemplate` answer the description was read from. */
  readAt: string;
  description: string;
}

export interface Described {
  template: Label;
  commit: string;
  description: Label;
}

export interface Fragment {
  path: Label;
  kind: "file" | "directory";
  executable: boolean;
  withheld: boolean;
  content: Content | null;
  files: Label[];
}
