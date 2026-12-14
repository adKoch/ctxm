// A stub of the local server's operations (docs/api/openapi.yaml): the contract's examples plus the stub's own cases.
// The UI's tests use it and `vite` (npm run dev) serves it for a manual check (docs/web-ui.md); not in the built UI.

import type { ComposeRequest, DescriptionRequest } from "../src/lib/api/types.ts";
import { CREATING, EDITING } from "./author-checks.ts";
import { StubAuthoring } from "./authoring.ts";
import { ContractExamples } from "./examples.ts";
import { isJson, unsupportedBody } from "./guard.ts";
import { StubLibrary } from "./library.ts";
import { refusal, type StubResponse, shownOf, templateNotFound } from "./names.ts";
import { queryRefusal } from "./parameters.ts";
import { ProjectRoutes } from "./project-routes.ts";
import type { StubProjects } from "./projects.ts";
import { gitNameRefusal } from "./template-names.ts";
import { StubVersions } from "./versions.ts";

export { DRAFT_HOSTILE_FILE, LINKED_TEMPLATE, MULTI, SEVERAL } from "./draft-cases.ts";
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

/** The saves `checkTemplate` names (its `save` words in the contract), each with its checks. */
const SAVES = new Map([
  ["new", CREATING],
  ["edit", EDITING],
]);

export class ContractStub {
  readonly examples: ContractExamples;
  /** The registered projects; tests change them through it (`editOnDisk`, `failNextWrite`). */
  readonly projects: StubProjects;
  /** The templates; tests change them through it (`deleteOnDisk`). */
  readonly library: StubLibrary;
  readonly #authoring: StubAuthoring;
  readonly #versions: StubVersions;
  readonly #projectRoutes: ProjectRoutes;

  constructor(examples = new ContractExamples()) {
    this.examples = examples;
    this.library = new StubLibrary(examples);
    this.#authoring = new StubAuthoring(this.library);
    this.#versions = new StubVersions(examples, this.library);
    this.#projectRoutes = new ProjectRoutes(examples);
    this.projects = this.#projectRoutes.projects;
  }

  /** The contract's response to the request; any 64-hex-digit token is taken as the start token. */
  answer(request: StubRequest): StubResponse {
    if (!BEARER.test(request.authorization ?? "")) {
      return { status: 401, body: this.examples.of("getLibrary", "401", "noToken") };
    }
    const url = new URL(request.url, "http://127.0.0.1");
    const projects = url.pathname.startsWith("/api/v1/projects");
    const routed = () => (projects ? this.#projectRoutes.answer(request, url) : this.#route(request, url));
    return unsupportedBody(this.examples, request) ?? queryRefusal(this.examples, request.method, url) ?? routed();
  }

  #route(request: StubRequest, url: URL): StubResponse {
    const operation = `${request.method} ${url.pathname}`;
    const query = url.searchParams.get("name") ?? url.searchParams.get("path") ?? "";
    switch (operation) {
      case "GET /api/v1/library":
        return { status: 200, body: this.examples.of("getLibrary", "200", "library") };
      case "GET /api/v1/templates":
        return { status: 200, body: this.library.list() };
      case "GET /api/v1/templates/detail":
        return this.#versions.template(url);
      case "GET /api/v1/templates/preview":
        return this.#versions.preview(url);
      case "GET /api/v1/templates/versions":
        return this.#versions.list(url);
      case "GET /api/v1/fragments":
        return fragmentAnswer(query, this.library.fragment(query));
      case "POST /api/v1/templates/compose":
        return this.#compose(request);
      case "POST /api/v1/templates/description":
        return this.#describe(request);
      case "GET /api/v1/templates/edit":
        return gitNameRefusal(query) ?? this.#authoring.read(query);
      case "POST /api/v1/templates/new":
        return this.#jsonOnly(request, "createTemplate") ?? this.#authoring.save(request.body, CREATING);
      case "POST /api/v1/templates/edit":
        return this.#jsonOnly(request, "saveTemplate") ?? this.#authoring.save(request.body, EDITING);
      case "POST /api/v1/templates/check":
        return this.#check(request);
      default:
        return refusal(400, "bad-request", `no operation ${shownOf(operation)}`);
    }
  }

  #compose(request: StubRequest): StubResponse {
    const form = this.#jsonOnly(request, "composeTemplate");
    if (form !== undefined) {
      return form;
    }
    const parsed = parseCompose(request.body);
    if (parsed === undefined) {
      return refusal(400, "bad-request", "the request body is not a compose request");
    }
    const refused = this.#composeRefusal(parsed) ?? this.library.clash(parsed.sources);
    return refused ?? { status: 201, body: this.library.compose(parsed) };
  }

  /** `checkTemplate` for the save its `save` parameter names; `queryRefusal` refused any word the contract lacks. */
  #check(request: StubRequest): StubResponse {
    const save = new URL(request.url, "http://127.0.0.1").searchParams.get("save");
    const kind = SAVES.get(save ?? "");
    if (kind === undefined) {
      return refusal(400, "bad-request", "the contract names a save the stub has no checks for");
    }
    return this.#jsonOnly(request, "checkTemplate") ?? this.#authoring.check(request.body, kind);
  }

  /** The server's 415 for a request its guard let through as bodiless (no body, or an empty one) and not JSON. */
  #jsonOnly(request: StubRequest, operationId: string): StubResponse | undefined {
    return isJson(request) ? undefined : { status: 415, body: this.examples.of(operationId, "415", "form") };
  }

  #describe(request: StubRequest): StubResponse {
    const form = this.#jsonOnly(request, "setTemplateDescription");
    if (form !== undefined) {
      return form;
    }
    const parsed = parseDescription(request.body);
    return parsed === undefined
      ? refusal(400, "bad-request", "the request body is not a description save")
      : this.library.describe(parsed);
  }

  /** What the server refuses before storing anything, in its order: name, sources, taken name, missing source, clash. */
  #composeRefusal({ name, sources: requested }: ComposeRequest): StubResponse | undefined {
    const sources = requested.map((source) => source.template);
    if (name === "" || name.includes("\\") || /[\p{Cc}\p{Cf}]/u.test(name)) {
      return refusal(400, "invalid-name", `\`${shownOf(name)}\` is not a valid template name`);
    }
    if (sources.length === 0) {
      return { status: 400, body: this.examples.of("composeTemplate", "400", "noSources") };
    }
    if (new Set(sources).size !== sources.length) {
      return refusal(400, "duplicate-source", "a source template is named twice");
    }
    if (this.library.template(name) !== undefined) {
      return refusal(409, "template-exists", `template \`${shownOf(name)}\` already exists`);
    }
    const missing = sources.find((source) => this.library.template(source) === undefined);
    return missing === undefined ? undefined : templateNotFound(missing);
  }
}

function fragmentAnswer(raw: string, fragment: unknown): StubResponse {
  const missing = refusal(404, "fragment-not-found", `fragment \`${shownOf(raw)}\` does not exist`);
  return fragment === undefined ? missing : { status: 200, body: fragment };
}

/** The request, when it holds exactly the contract's fields (the server refuses unknown ones). */
function parseCompose(body: string | null): ComposeRequest | undefined {
  const parsed = parseObject(body, ["name", "sources", "description"]);
  const valid =
    typeof parsed?.name === "string" &&
    Array.isArray(parsed.sources) &&
    parsed.sources.every(isComposeSource) &&
    (parsed.description === undefined || parsed.description === null || typeof parsed.description === "string");
  return valid ? (parsed as unknown as ComposeRequest) : undefined;
}

function isComposeSource(source: unknown): boolean {
  const fields = typeof source === "object" && source !== null ? Object.keys(source) : [];
  const { template, follow } = (source ?? {}) as Record<string, unknown>;
  return fields.length === 2 && typeof template === "string" && typeof follow === "boolean";
}

function parseDescription(body: string | null): DescriptionRequest | undefined {
  const parsed = parseObject(body, ["name", "readAt", "description"]);
  const fields = [parsed?.name, parsed?.readAt, parsed?.description];
  return fields.every((field) => typeof field === "string") ? (parsed as unknown as DescriptionRequest) : undefined;
}

/** A JSON object with no field outside `known`, or undefined. */
function parseObject(body: string | null, known: string[]): Record<string, unknown> | undefined {
  try {
    const parsed: unknown = JSON.parse(body ?? "");
    const isObject = typeof parsed === "object" && parsed !== null && !Array.isArray(parsed);
    const closed = isObject && Object.keys(parsed).every((field) => known.includes(field));
    return closed ? (parsed as Record<string, unknown>) : undefined;
  } catch {
    return undefined;
  }
}
