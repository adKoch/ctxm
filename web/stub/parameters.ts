// The server's closed query parameters: a read names its parameters, and any other, or one given twice, is
// `400 bad-request` (`deny_unknown_fields`), so a `version` is never ignored by a read that takes none. The first
// parameter named is required: without it the server's query is refused as missing a field.

import { refusal, type StubResponse, shownOf } from "./names.ts";

/** The parameters of a read at a version (getTemplate, previewTemplate), and of one at the library as it is now. */
export const AT_VERSION = ["name", "version"];
export const NAME_ONLY = ["name"];
export const PATH_ONLY = ["path"];

export function parameterRefusal(url: URL, allowed: string[]): StubResponse | undefined {
  const names = [...url.searchParams.keys()];
  const unknown = names.find((name) => !allowed.includes(name));
  if (unknown !== undefined) {
    return refusal(400, "bad-request", `unknown query parameter \`${shownOf(unknown)}\``);
  }
  if (names.length !== new Set(names).size) {
    return refusal(400, "bad-request", "a query parameter is given twice");
  }
  return names.includes(allowed[0] ?? "") ? undefined : refusal(400, "bad-request", `missing field \`${allowed[0]}\``);
}
