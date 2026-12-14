// The draft's preview in the API contract, docs/api/openapi.yaml (components/schemas): getDraftPreview, what applying
// a project's draft would write (REQ-009 §2.4, §2a.7). Read-only: the UI never writes a draft.

import type { PlanClashes } from "./clash-types";
import type { DiffLine, ReviewedFile, TemplateInstance } from "./project-types";
import type { Content, Label } from "./types";

/** Where a line of a previewed file comes from; the project's own layer is `own`, never a template name. */
export type LineSource =
  /** `template` can be a linked template's own name, not one of `DraftPreview.templates`. */
  { origin: "template"; template: Label } | { origin: "own" } | { origin: "existing" };

/** A file applying the draft would write: its review, and what the result holds. */
export interface PreviewedFile extends ReviewedFile {
  /** False for a file ctxm no longer manages after the draft (a kept file of a dropped template or own part). */
  managed: boolean;
  /** The file after applying the draft; null when it is absent then, or withheld. */
  content: Content | null;
  /** One per line of `content`; empty when `content` is null. */
  lineSources: LineSource[];
  /** The difference from the file on disk to `content`. */
  diff: DiffLine[];
}

export interface DraftPreview {
  project: Label;
  /** The draft's template instances' canonical labels, in the order they are flattened in. */
  templates: Label[];
  /** Structured drafted template instances in order (contract 0.8.0). */
  instances: TemplateInstance[];
  /** The targets of the draft's own files (the project's own layer). */
  own: Label[];
  /** The library commit the draft was made at, as `draft.toml` holds it: plain text, not checked. */
  draftCommit: string;
  /** The library commit the preview is planned at. */
  commit: string;
  /** The library moved since the draft was made, for a template the draft holds no pin for (REQ-009 §2a.2). */
  libraryChanged: boolean;
  /** Those templates, in the draft's order: empty exactly when `libraryChanged` is false. */
  changedTemplates: Label[];
  planId: string;
  /** The targets in the draft's order, then the managed files no part of it writes any more. */
  files: PreviewedFile[];
  /** The clash warning of the templates the draft's plan reads (contract 0.7.0). */
  clashes: PlanClashes;
}
