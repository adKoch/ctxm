// The server's closed query parameters: every operation takes only the parameters its contract entry declares, and
// any other, or one given twice, is `400 bad-request` (`deny_unknown_fields`) before the operation runs, so a field
// is never ignored, a `version` by a read that takes none included. A read's first parameter named is required:
// without it the server's query is refused as missing a field.

import type { ContractExamples } from "./examples.ts";
import { refusal, type StubResponse, shownOf } from "./names.ts";

/** The parameters of a read at a version (getTemplate, previewTemplate), and of one at the library as it is now. */
export const AT_VERSION = ["name", "version"];
export const NAME_ONLY = ["name"];
export const PATH_ONLY = ["path"];

const API_BASE = "/api/v1";

/** Every operation's refusal of a query field its contract entry does not declare; undefined for no operation. */
export function queryRefusal(contract: ContractExamples, method: string, url: URL): StubResponse | undefined {
  const path = url.pathname.startsWith(API_BASE) ? url.pathname.slice(API_BASE.length) : url.pathname;
  const declared = contract.queryParameters(method, path);
  return declared === undefined ? undefined : undeclaredRefusal(url, declared);
}

export function parameterRefusal(url: URL, allowed: string[]): StubResponse | undefined {
  const required = allowed[0] ?? "";
  const missing = url.searchParams.has(required)
    ? undefined
    : refusal(400, "bad-request", `missing field \`${required}\``);
  return undeclaredRefusal(url, allowed) ?? missing;
}

function undeclaredRefusal(url: URL, declared: string[]): StubResponse | undefined {
  const names = [...url.searchParams.keys()];
  const unknown = names.find((name) => !declared.includes(name));
  if (unknown !== undefined) {
    return refusal(400, "bad-request", `unknown query parameter \`${shownOf(unknown)}\``);
  }
  return names.length === new Set(names).size
    ? undefined
    : refusal(400, "bad-request", "a query parameter is given twice");
}
