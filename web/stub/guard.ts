// What the server's guard answers before any operation reads its query: a body that is not JSON is `415`.

import type { StubRequest } from "./contract.ts";
import type { ContractExamples } from "./examples.ts";
import type { StubResponse } from "./names.ts";
import { apiPath } from "./parameters.ts";

/** The contract's 415 for a POST whose body is not JSON; undefined for any other request. */
export function unsupportedBody(examples: ContractExamples, request: StubRequest, url: URL): StubResponse | undefined {
  const operation = examples.operationAt(request.method, apiPath(url));
  if (request.method !== "POST" || request.body === null || isJson(request) || operation === undefined) {
    return undefined;
  }
  return { status: 415, body: examples.of(operation, "415", "form") };
}

/** The type's essence, its parameters left out, is `application/json`, case ignored, as the guard compares it. */
export function isJson(request: StubRequest): boolean {
  const essence = (request.contentType ?? "").split(";")[0] ?? "";
  return essence.trim().toLowerCase() === "application/json";
}
