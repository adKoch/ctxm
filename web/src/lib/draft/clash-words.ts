// How the UI words a plan's clash pins, as `ctxm status` does: a version, a commit, or the library as opened.

import type { ClashPin } from "../api/clash-types";

/** `version 2.0`, `commit 3f2c1a9e0b7d` (a full id is long) or `the library as opened`; version and commit are plain ASCII. */
export function pinWords(pin: ClashPin): string {
  if (pin.kind === "version") {
    return `version ${pin.version}`;
  }
  if (pin.kind === "commit") {
    return `commit ${pin.commit?.slice(0, 12)}`;
  }
  return "the library as opened";
}
