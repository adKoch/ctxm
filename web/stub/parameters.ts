// The server's closed query parameters: every operation takes only the parameters its contract entry declares, and any
// other, one given twice, or a required one left out is `400 bad-request` before the operation runs, so a field is
// never ignored. The words are the server's (`crates/server/src/api/request/words.rs`); the unknown name is shown
// escaped and cut, its value never.

import type { ContractExamples, QueryParameter } from "./examples.ts";
import { refusal, type StubResponse, shownWithin } from "./names.ts";

const API_BASE = "/api/v1";

/** The longest an echoed parameter name prints, escapes counted (the server's `SHOWN_NAME_LENGTH`). */
const SHOWN_NAME_LENGTH = 40;

/** The request's path below `/api/v1`: the contract's key for its operation. */
export function apiPath(url: URL): string {
  return url.pathname.startsWith(API_BASE) ? url.pathname.slice(API_BASE.length) : url.pathname;
}

/** Every operation's refusal of its query, in the server's order; undefined when the query is as declared. */
export function queryRefusal(contract: ContractExamples, method: string, url: URL): StubResponse | undefined {
  const declared = contract.queryParameters(method, apiPath(url));
  return declared === undefined ? undefined : refusalOfQuery(url, declared);
}

function refusalOfQuery(url: URL, declared: QueryParameter[]): StubResponse | undefined {
  const names = [...url.searchParams.keys()];
  const unknown = names.find((name) => !declared.some((parameter) => parameter.name === name));
  if (unknown !== undefined) {
    return refusal(400, "bad-request", `unknown query parameter "${shownWithin(unknown, SHOWN_NAME_LENGTH)}"`);
  }
  if (names.length !== new Set(names).size) {
    return refusal(400, "bad-request", "a query parameter is given twice");
  }
  const missing = declared.find((parameter) => parameter.required && !names.includes(parameter.name));
  return missing === undefined ? undefined : refusal(400, "bad-request", `missing query parameter "${missing.name}"`);
}
