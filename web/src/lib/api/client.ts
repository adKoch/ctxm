// The only way the UI reaches anything: the local server's API under /api/v1 on the page's own origin
// (docs/api/openapi.yaml). Every request carries the start token as a Bearer header and nothing else carries it.

import type {
  Composed,
  ComposeRequest,
  ErrorBody,
  Flattened,
  Fragment,
  Library,
  Template,
  TemplateList,
} from "./types";

export const API_BASE = "/api/v1";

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

export type FetchLike = (input: string, init: RequestInit) => Promise<Response>;

export interface ApiClientOptions {
  token: string;
  /** The page's origin, `location.origin`; every request goes there. */
  origin: string;
  fetch?: FetchLike;
}

type Query = Record<string, string>;

export class ApiClient {
  readonly #token: string;
  readonly #origin: string;
  readonly #fetch: FetchLike;

  constructor(options: ApiClientOptions) {
    this.#token = options.token;
    this.#origin = options.origin;
    this.#fetch = options.fetch ?? ((input, init) => fetch(input, init));
  }

  getLibrary(): Promise<Library> {
    return this.#request("GET", "/library");
  }

  listTemplates(): Promise<TemplateList> {
    return this.#request("GET", "/templates");
  }

  /** `name` is a Label's `raw`. */
  getTemplate(name: string): Promise<Template> {
    return this.#request("GET", "/templates/detail", { name });
  }

  previewTemplate(name: string): Promise<Flattened> {
    return this.#request("GET", "/templates/preview", { name });
  }

  getFragment(path: string): Promise<Fragment> {
    return this.#request("GET", "/fragments", { path });
  }

  composeTemplate(request: ComposeRequest): Promise<Composed> {
    return this.#request("POST", "/templates/compose", undefined, request);
  }

  /** The URL of an operation: always `/api/v1` on the page's origin; names travel raw, percent-encoded. */
  url(path: string, query?: Query): string {
    const url = new URL(API_BASE + path, this.#origin);
    for (const [key, value] of Object.entries(query ?? {})) {
      url.searchParams.set(key, value);
    }
    return url.href;
  }

  async #request<T>(method: "GET" | "POST", path: string, query?: Query, body?: unknown): Promise<T> {
    const response = await this.#fetch(this.url(path, query), this.#init(method, body)).catch(unreachable);
    const parsed: unknown = await response.json().catch(() => undefined);
    if (!response.ok || parsed === undefined) {
      throw refusal(response.status, parsed);
    }
    return parsed as T;
  }

  #init(method: "GET" | "POST", body: unknown): RequestInit {
    const headers: Record<string, string> = { Accept: "application/json", Authorization: `Bearer ${this.#token}` };
    if (body !== undefined) {
      headers["Content-Type"] = "application/json";
    }
    return {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
      // No cookies, no cache, no redirect elsewhere (docs/api/README.md, Security).
      credentials: "omit",
      cache: "no-store",
      redirect: "error",
    };
  }
}

function unreachable(): never {
  throw new ApiError(0, "unreachable", "the ctxm server cannot be reached; is `ctxm serve` still running?");
}

/** The error a failed response names, or `bad-response` when it carries no error body. */
function refusal(status: number, parsed: unknown): ApiError {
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
