// How a request to the local server fails: the server's fixed word and its message, or the client's own word when
// the server cannot be reached or answers without an error body.

import type { ErrorBody } from "./types";

/** A refusal or failure, with the server's fixed word and its (already escaped) message. */
export class ApiError extends Error {
  readonly status: number;
  readonly word: string;

  constructor(status: number, word: string, message: string) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.word = word;
  }
}

export function unreachable(): never {
  throw new ApiError(0, "unreachable", "the ctxm server cannot be reached; is `ctxm serve` still running?");
}

/** The error a failed response names, or `bad-response` when it carries no error body. */
export function refusal(status: number, parsed: unknown): ApiError {
  if (isErrorBody(parsed)) {
    return new ApiError(status, parsed.error, parsed.message);
  }
  return new ApiError(status, "bad-response", `the server answered ${status} without an error body`);
}

function isErrorBody(value: unknown): value is ErrorBody {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const record = value as Record<string, unknown>;
  return typeof record.error === "string" && typeof record.message === "string";
}
