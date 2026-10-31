// What a status badge shows: a file state's word (the contract's, as `ctxm status` prints it) and its tone, one
// colour per state (tokens.css, --badge-<tone>-*). The word is always shown, so the colour is never the only sign.

import type { FileState } from "../api/project-types";

/** A badge's colour family; each has a background and a text token in both themes. */
export type Tone = "danger" | "warning" | "success" | "neutral" | "accent" | "info";

/** Every tone, for the contrast check of the themes. */
export const TONES: readonly Tone[] = ["danger", "warning", "success", "neutral", "accent", "info"];

/** Each file state's tone: no two states share one. */
export const STATE_TONES: Readonly<Record<FileState, Tone>> = {
  conflicted: "danger",
  modified: "warning",
  unchanged: "success",
  missing: "neutral",
  unreadable: "accent",
};
