// A plan's clash warning in the API contract, docs/api/openapi.yaml (components/schemas): the `clashes` of
// getIncoming and getDraftPreview (REQ-010 d). Re-exported by `types.ts`.

import type { Label } from "./types";
import type { Version } from "./version-types";

/**
 * How a clash names the state of the library a template is read at; the core's words. A project's plan reads every
 * template at a `version` or a `commit`; `now` (the library as opened, neither) is listed as the core's pin has it.
 */
export type PinKind = "version" | "commit" | "now";

/** One of the two pins of a clash: its word, and the version or the commit the word stands for. */
export interface ClashPin {
  kind: PinKind;
  /** The version read, for `version`; null for the other kinds. */
  version: Version | null;
  /** The commit read, its full id, for `commit`; null for the other kinds. */
  commit: string | null;
}

/** A newer release that would remove a clash, each side as `<template>@<version>`. */
export interface ClashRemedy {
  /** The release to move to (`python@1.1`). */
  release: Label;
  /** What that release links (`coding@3.0`). */
  links: Label;
}

/** An entry two pins both write: paths only, never content. */
export interface ClashEntry {
  fragment: Label;
  target: Label;
}

/** Two pins of one template writing the same entries; the entries of `used`, linked later, are the ones written. */
export interface ClashGroup {
  /** Often a template the plan's templates link, not one of the reply's `templates`. */
  template: Label;
  replaced: ClashPin;
  used: ClashPin;
  /** Null when no release removes the clash. */
  removedBy: ClashRemedy | null;
  entries: ClashEntry[];
}

/**
 * A plan's clash warning: the groups read (none when nothing clashes), or the word that they could not be read.
 * `unread` has no groups to read, so "not known" cannot be shown as "nothing clashes"; why is never sent.
 */
export type PlanClashes = { state: "read"; groups: ClashGroup[] } | { state: "unread" };
