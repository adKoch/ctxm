// A stub of the local server's operations (docs/api/openapi.yaml), answering from the contract's examples plus the
// stub's own cases (stub/names.ts, stub/projects.ts). The UI's tests use it, and `vite` (npm run dev) serves it for a
// manual check in a browser (docs/web-ui.md). Not part of the built UI.

import type { ComposeRequest } from "../src/lib/api/types.ts";
import { ContractExamples } from "./examples.ts";
import { StubLibrary } from "./library.ts";
import { refusal, type StubResponse, shownOf } from "./names.ts";
import { ProjectRoutes } from "./project-routes.ts";
import type { StubProjects } from "./projects.ts";

export { ContractExamples } from "./examples.ts";
export { HOSTILE, HOSTILE_CONTENT, label, type StubResponse, shownOf } from "./names.ts";
export { CRLF_FILE, CRLF_MARKED, GAME, HOSTILE_FILE, HOSTILE_PROJECT, OLD_POC } from "./project-cases.ts";

export interface StubRequest {
  method: string;
  /** Path and query, as sent: `/api/v1/templates/detail?name=rust`. */
  url: string;
  authorization: string | null;
  contentType: string | null;
  body: string | null;
}

const BEARER = /^Bearer [0-9a-f]{64}$/;

export class ContractStub {
  readonly examples: ContractExamples;
  /** The registered projects; tests change them through it (`editOnDisk`, `failNextWrite`). */
  readonly projects: StubProjects;
  readonly #library: StubLibrary;
  readonly #projectRoutes: ProjectRoutes;

  constructor(examples = new ContractExamples()) {
    this.examples = examples;
    this.#library = new StubLibrary(examples);
    this.#projectRoutes = new ProjectRoutes(examples);
    this.projects = this.#projectRoutes.projects;
  }

  /** The contract's response to the request; any 64-hex-digit token is taken as the start token. */
  answer(request: StubRequest): StubResponse {
    if (!BEARER.test(request.authorization ?? "")) {
      return { status: 401, body: this.examples.of("getLibrary", "401", "noToken") };
    }
    const url = new URL(request.url, "http://127.0.0.1");
    if (url.pathname.startsWith("/api/v1/projects")) {
      return this.#projectRoutes.answer(request, url);
    }
    const query = url.searchParams.get("name") ?? url.searchParams.get("path") ?? "";
    return this.#route(`${request.method} ${url.pathname}`, query, request);
  }

  #route(operation: string, query: string, request: StubRequest): StubResponse {
    switch (operation) {
      case "GET /api/v1/library":
        return { status: 200, body: this.examples.of("getLibrary", "200", "library") };
      case "GET /api/v1/templates":
        return { status: 200, body: this.#library.list() };
      case "GET /api/v1/templates/detail":
        return found(this.#library.template(query)) ?? templateNotFound(query);
      case "GET /api/v1/templates/preview":
        return found(this.#library.preview(query)) ?? templateNotFound(query);
      case "GET /api/v1/fragments":
        return found(this.#library.fragment(query)) ?? fragmentNotFound(query);
      case "POST /api/v1/templates/compose":
        return this.#compose(request);
      default:
        return refusal(400, "bad-request", `no operation ${shownOf(operation)}`);
    }
  }

  #compose(request: StubRequest): StubResponse {
    if (!(request.contentType ?? "").startsWith("application/json")) {
      return { status: 415, body: this.examples.of("composeTemplate", "415", "form") };
    }
    const parsed = parseCompose(request.body);
    if (parsed === undefined) {
      return refusal(400, "bad-request", "the request body is not a compose request");
    }
    const refused = this.#composeRefusal(parsed);
    return refused ?? { status: 201, body: this.#library.compose(parsed) };
  }

  /** What the server refuses before storing anything, in its order: name, sources, taken name, missing source. */
  #composeRefusal({ name, sources }: ComposeRequest): StubResponse | undefined {
    if (name === "" || name.includes("\\") || /[\p{Cc}\p{Cf}]/u.test(name)) {
      return refusal(400, "invalid-name", `\`${shownOf(name)}\` is not a valid template name`);
    }
    if (sources.length === 0) {
      return { status: 400, body: this.examples.of("composeTemplate", "400", "noSources") };
    }
    if (new Set(sources).size !== sources.length) {
      return refusal(400, "duplicate-source", "a source template is named twice");
    }
    if (this.#library.template(name) !== undefined) {
      return refusal(409, "template-exists", `template \`${shownOf(name)}\` already exists`);
    }
    const missing = sources.find((source) => this.#library.template(source) === undefined);
    return missing === undefined ? undefined : templateNotFound(missing);
  }
}

function found(body: unknown): StubResponse | undefined {
  return body === undefined ? undefined : { status: 200, body };
}

function templateNotFound(raw: string): StubResponse {
  return refusal(404, "template-not-found", `template \`${shownOf(raw)}\` does not exist`);
}

function fragmentNotFound(raw: string): StubResponse {
  return refusal(404, "fragment-not-found", `fragment \`${shownOf(raw)}\` does not exist`);
}

function parseCompose(body: string | null): ComposeRequest | undefined {
  try {
    const parsed = JSON.parse(body ?? "") as Partial<ComposeRequest>;
    const valid =
      typeof parsed.name === "string" &&
      (parsed.join === "link" || parsed.join === "copy") &&
      Array.isArray(parsed.sources) &&
      parsed.sources.every((source) => typeof source === "string");
    return valid ? (parsed as ComposeRequest) : undefined;
  } catch {
    return undefined;
  }
}
