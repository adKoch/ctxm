// The stub's routes of the project operations (`/api/v1/projects...`), with the request checks the server makes
// before an operation runs: a JSON body, and a closed request object.

import type { StubRequest } from "./contract.ts";
import type { ContractExamples } from "./examples.ts";
import { refusal, type StubResponse, shownOf } from "./names.ts";
import { StubProjects } from "./projects.ts";
import type { ResolutionBody } from "./resolution.ts";

type Parse = (body: string | null) => ResolutionBody | undefined;

export class ProjectRoutes {
  /** The registered projects; tests change them through it (`editOnDisk`, `failNextWrite`). */
  readonly projects: StubProjects;
  readonly #examples: ContractExamples;

  constructor(examples: ContractExamples) {
    this.#examples = examples;
    this.projects = new StubProjects(examples);
  }

  answer(request: StubRequest, url: URL): StubResponse {
    const project = url.searchParams.get("project") ?? "";
    const file = url.searchParams.get("file") ?? "";
    const operation = `${request.method} ${url.pathname}`;
    switch (operation) {
      case "GET /api/v1/projects":
        return { status: 200, body: this.projects.list() };
      case "GET /api/v1/projects/status":
        return this.projects.status(project);
      case "GET /api/v1/projects/diff":
        return this.projects.localDiff(project);
      case "GET /api/v1/projects/incoming":
        return this.projects.incoming(project);
      case "GET /api/v1/projects/draft":
        return this.projects.draftPreview(project);
      case "GET /api/v1/projects/conflict":
        return this.projects.conflict(project, file);
      case "POST /api/v1/projects/resolution/plan":
        return this.#withBody(request, parsePlan, (body) => this.projects.planResolution(body));
      case "POST /api/v1/projects/resolution":
        return this.#withBody(request, parseResolve, (body) => this.projects.resolve(body));
      default:
        return refusal(400, "bad-request", `no operation ${shownOf(operation)}`);
    }
  }

  #withBody(request: StubRequest, parse: Parse, then: (body: ResolutionBody) => StubResponse): StubResponse {
    if (!(request.contentType ?? "").startsWith("application/json")) {
      return { status: 415, body: this.#examples.of("resolveConflict", "415", "form") };
    }
    const parsed = parse(request.body);
    return parsed === undefined
      ? refusal(400, "bad-request", "the request body is not a resolution request")
      : then(parsed);
  }
}

/** A `ResolutionRequest`: no `planId`. */
function parsePlan(body: string | null): ResolutionBody | undefined {
  const parsed = parseResolution(body);
  return parsed?.planId === undefined ? parsed : undefined;
}

/** A `ResolveRequest`: with a `planId`. */
function parseResolve(body: string | null): ResolutionBody | undefined {
  const parsed = parseResolution(body);
  return parsed?.planId === undefined ? undefined : parsed;
}

const FIELDS = new Set(["project", "file", "content", "planId"]);

/** Closed, as the contract's request schemas are. */
function parseResolution(body: string | null): ResolutionBody | undefined {
  try {
    const parsed = JSON.parse(body ?? "") as Record<string, unknown>;
    const valid =
      Object.keys(parsed).every((key) => FIELDS.has(key)) &&
      typeof parsed.project === "string" &&
      typeof parsed.file === "string" &&
      isContent(parsed.content) &&
      (parsed.planId === undefined || (typeof parsed.planId === "string" && /^[0-9a-f]{64}$/.test(parsed.planId)));
    return valid ? (parsed as unknown as ResolutionBody) : undefined;
  } catch {
    return undefined;
  }
}

function isContent(value: unknown): boolean {
  if (value === undefined) {
    return true;
  }
  const content = value as Record<string, unknown> | null;
  return (content?.encoding === "utf-8" || content?.encoding === "base64") && typeof content.text === "string";
}
