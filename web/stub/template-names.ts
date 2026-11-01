// The server's template-name rules, as far as the stub refuses names: `check_storable` for the description save, and
// its `.git` rule alone for a read or preview.

import { refusal, type StubResponse, shownOf } from "./names.ts";

/** The core's `check_storable`: relative, canonical, no `..`, no `.git` segment, no backslash or hidden character. */
export function isStorableName(name: string): boolean {
  if (name === "" || /^(\/|[A-Za-z]:)/.test(name) || name.includes("\\") || /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u.test(name)) {
    return false;
  }
  // A trailing dot refuses `.` and `..` too.
  const refused = (segment: string) => segment === "" || /[. ]$/.test(segment);
  return !name.split("/").some(refused) && !hasGitSegment(name);
}

/**
 * The server's refusal of a read or preview of a name with a `.git` segment (`check_storable`). Only that rule: the
 * stub's hostile names (RLO, ZWSP) stay readable, as the tests that show them need.
 */
export function gitNameRefusal(name: string): StubResponse | undefined {
  if (!hasGitSegment(name)) {
    return undefined;
  }
  const problem = "a path segment is `.git`, which git keeps for itself";
  return refusal(400, "invalid-name", `template name \`${shownOf(name)}\` is refused: ${problem}`);
}

function hasGitSegment(name: string): boolean {
  return name.split("/").some((segment) => segment.toLowerCase() === ".git");
}
