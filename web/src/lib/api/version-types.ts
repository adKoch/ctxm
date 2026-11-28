// A template's versions in the API contract, docs/api/openapi.yaml (components/schemas): listTemplateVersions, and
// the `version` getTemplate and previewTemplate read at (REQ-010 §2.7, A1.2). Re-exported by `types.ts`.

import type { Label } from "./types";

/**
 * A version as its owner wrote it: `2.0`, `2.1.3`, `2.1-a`. The contract gives it as a pattern, never a list; the
 * server's grammar decides. Plain ASCII, never escaped, so it is shown as it is.
 */
export type Version = string;

/** One released version (porcelain `version`). */
export interface Release {
  version: Version;
  /** The library commit the release marks, its full id. */
  commit: string;
  /** Seconds since the Unix epoch; it orders versions with equal numbers. */
  releasedAt: number;
}

export interface TemplateVersions {
  template: Label;
  /** The latest first; empty for a template never released. */
  versions: Release[];
}
