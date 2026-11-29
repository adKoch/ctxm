// What the server's guard answers before any operation reads its query: a body that is not JSON is `415`.

import type { StubRequest } from "./contract.ts";
import type { ContractExamples } from "./examples.ts";
import type { StubResponse } from "./names.ts";

/** Every operation's 415 is the one shared response of the contract; this operation names it. */
const SHARED_415_OPERATION = "createTemplate";

/** The contract's 415 for a request of any method and path whose body is not JSON; undefined for any other. */
export function unsupportedBody(examples: ContractExamples, request: StubRequest): StubResponse | undefined {
  if (request.body === null || request.body === "" || isJson(request)) {
    return undefined;
  }
  return { status: 415, body: examples.of(SHARED_415_OPERATION, "415", "form") };
}

/** The type's essence, its parameters left out, is `application/json`, case ignored, as the guard compares it. */
export function isJson(request: StubRequest): boolean {
  const essence = (request.contentType ?? "").split(";")[0] ?? "";
  return essence.trim().toLowerCase() === "application/json";
}
