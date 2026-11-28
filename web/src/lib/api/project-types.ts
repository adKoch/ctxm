// The project side of the API contract, docs/api/openapi.yaml (components/schemas): listProjects, getProjectStatus,
// getLocalDiff, getIncoming, getConflict, planResolution, resolveConflict. Re-exported by `types.ts`; the
// draft's preview is in `draft-types.ts`, a plan's clash warning in `clash-types.ts`.

import type { PlanClashes } from "./clash-types";
import type { CliExit, Content, Label, MergeType } from "./types";

/** Why a file can run code (ADR-008); shown prominently wherever it appears. */
export type Mark = "executable" | "script" | "envrc" | "mcp-servers" | "claude-settings" | "git-folder";

export type Warning =
  | "exists"
  | "no-merge-type"
  | "existing-invalid-toml"
  | "existing-invalid-json"
  | "existing-not-utf8"
  | "fragment-invalid-toml"
  | "fragment-invalid-json"
  | "fragment-not-utf8";

/** A managed file's state; `conflicted` wins over what is on disk. */
export type FileState = "conflicted" | "unchanged" | "modified" | "missing" | "unreadable";

/** One line of a unified diff as `ctxm diff` prints it, already escaped: displayed as it is. */
export type DiffLine = string;

export interface ProjectSummary {
  path: Label;
  templates: Label[];
  presence: "present" | "missing";
}

export interface ProjectList {
  projects: ProjectSummary[];
}

export interface AppliedTemplate {
  name: Label;
  source: string;
  commit: string;
}

export interface FileStatus {
  path: Label;
  state: FileState;
  /** Deprecated for display since contract 0.6.0 (`.` for an own file): screens show `templates` and `own`. */
  template: Label;
  /** Every template writing the file, in the lock's order; never the project's own layer. */
  templates: Label[];
  /** The project's own layer writes the file too. */
  own: boolean;
  reason: string | null;
}

export interface ProjectStatus {
  project: Label;
  templates: AppliedTemplate[];
  files: FileStatus[];
  conflictedFiles: number;
  cli: CliExit;
}

export interface FileDiff {
  path: Label;
  state: FileState;
  withheld: boolean;
  lines: DiffLine[];
}

export interface UnreadableFile {
  path: Label;
  reason: string;
}

export interface LocalDiff {
  project: Label;
  files: FileDiff[];
  unreadable: UnreadableFile[];
  cli: CliExit;
}

export type ReviewedChange = "create" | "modify" | "unchanged" | "skip" | "drop" | "keep";

export interface ReviewedFile {
  path: Label;
  change: ReviewedChange;
  mergeType: MergeType | "none";
  executable: boolean;
  conflicted: boolean;
  marks: Mark[];
  warnings: Warning[];
  withheld: boolean;
}

export interface Incoming {
  project: Label;
  /** The first template, as the CLI's `plan` record names it. */
  template: Label;
  /** Every template of the project in the order they were added, planned as one whole, each to its own pin. */
  templates: Label[];
  source: string;
  /** The first template's pinned commit before the update. */
  fromCommit: string;
  /** The first template's pinned commit after it (contract 0.7.0): can be an older release commit. */
  toCommit: string;
  upToDate: boolean;
  planId: string;
  codeRunningChanges: number;
  conflictedFiles: number;
  files: ReviewedFile[];
  lines: DiffLine[];
  /** The clash warning of the templates the plan reads after the update (contract 0.7.0). */
  clashes: PlanClashes;
}

export interface Marker {
  line: number;
  text: string;
}

export interface ConflictView {
  project: Label;
  path: Label;
  /** The file on disk with its markers; null when it is missing (a modify/delete conflict). */
  current: Content | null;
  /** The template's side, the update's new render. */
  rendered: Content;
  executable: boolean;
  marks: Mark[];
  firstMarker: Marker | null;
}

/** Raw project and file; without `content` the file on disk is checked, as `ctxm resolve` does. */
export interface ResolutionRequest {
  project: string;
  file: string;
  content?: Content;
}

export interface ResolveRequest extends ResolutionRequest {
  planId: string;
}

export interface ResolutionReview {
  path: Label;
  planId: string;
  change: "create" | "modify" | "unchanged";
  executable: boolean;
  marks: Mark[];
  codeRunningChanges: 0 | 1;
  lines: DiffLine[];
  conflictsLeft: number;
}

export interface Resolved {
  path: Label;
  conflictsLeft: number;
  cli: CliExit;
}
