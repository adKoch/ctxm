// The only way the UI reaches anything: the local server's API under /api/v1 on the page's own origin
// (docs/api/openapi.yaml). Every request carries the start token as a Bearer header and nothing else carries it.

import type { DraftPreview } from "./draft-types";
import { refusal, unreachable } from "./error";
import type {
  Authored,
  AuthorRequest,
  CheckedSave,
  CheckedTemplate,
  Composed,
  ComposeRequest,
  ConflictView,
  Described,
  DescriptionRequest,
  EditableTemplate,
  Flattened,
  Fragment,
  Incoming,
  Library,
  LocalDiff,
  ProjectList,
  ProjectStatus,
  ResolutionRequest,
  ResolutionReview,
  Resolved,
  ResolveRequest,
  Template,
  TemplateList,
  TemplateVersions,
  Version,
} from "./types";

export { ApiError } from "./error";

export const API_BASE = "/api/v1";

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

  /** `name` is a Label's `raw`; with `version`, the template as that release holds it, read-only. */
  getTemplate(name: string, version?: Version): Promise<Template> {
    return this.#request("GET", "/templates/detail", withVersion({ name }, version));
  }

  previewTemplate(name: string, version?: Version, presets?: string[]): Promise<Flattened> {
    return this.#request("GET", "/templates/preview", withPresets(withVersion({ name }, version), presets));
  }

  /** The template's released versions, the latest first; empty for one never released. */
  listTemplateVersions(name: string): Promise<TemplateVersions> {
    return this.#request("GET", "/templates/versions", { name });
  }

  getFragment(path: string): Promise<Fragment> {
    return this.#request("GET", "/fragments", { path });
  }

  composeTemplate(request: ComposeRequest): Promise<Composed> {
    return this.#request("POST", "/templates/compose", undefined, request);
  }

  /** Saves a local template's description as one library commit; refused (`library-changed`) when the library moved on since `readAt`. */
  setTemplateDescription(request: DescriptionRequest): Promise<Described> {
    return this.#request("POST", "/templates/description", undefined, request);
  }

  /** A local template with each fragment's content and code marks, and the commit a save sends back as `readAt`. */
  getTemplateForEditing(name: string): Promise<EditableTemplate> {
    return this.#request("GET", "/templates/edit", { name });
  }

  /** Stores a new template as one library commit; refused (`library-changed`) when the library moved on since `readAt`. */
  createTemplate(request: AuthorRequest): Promise<Authored> {
    return this.#request("POST", "/templates/new", undefined, request);
  }

  /** Stores an edited local template, the whole template after the edit, as one library commit. */
  saveTemplate(request: AuthorRequest): Promise<Authored> {
    return this.#request("POST", "/templates/edit", undefined, request);
  }

  /** A draft checked as its save would be, with each entry's code marks or the save's refusal; nothing is written. */
  checkTemplate(save: CheckedSave, request: AuthorRequest): Promise<CheckedTemplate> {
    return this.#request("POST", "/templates/check", { save }, request);
  }

  listProjects(): Promise<ProjectList> {
    return this.#request("GET", "/projects");
  }

  /** `project` is the registered path's `raw`. */
  getProjectStatus(project: string): Promise<ProjectStatus> {
    return this.#request("GET", "/projects/status", { project });
  }

  getLocalDiff(project: string, file?: string): Promise<LocalDiff> {
    return this.#request("GET", "/projects/diff", withFile({ project }, file));
  }

  getIncoming(project: string, file?: string): Promise<Incoming> {
    return this.#request("GET", "/projects/incoming", withFile({ project }, file));
  }

  /** What applying the project's draft would write, read-only; refused (`no-draft`) when the project has none. */
  getDraftPreview(project: string): Promise<DraftPreview> {
    return this.#request("GET", "/projects/draft", { project });
  }

  getConflict(project: string, file: string): Promise<ConflictView> {
    return this.#request("GET", "/projects/conflict", { project, file });
  }

  /** The review of a resolution; the server writes nothing. */
  planResolution(request: ResolutionRequest): Promise<ResolutionReview> {
    return this.#request("POST", "/projects/resolution/plan", undefined, request);
  }

  /** Writes the reviewed plan `planId` names; the UI calls it only after the user confirmed that review. */
  resolveConflict(request: ResolveRequest): Promise<Resolved> {
    return this.#request("POST", "/projects/resolution", undefined, request);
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

function withFile(query: Query, file: string | undefined): Query {
  return file === undefined ? query : { ...query, file };
}

function withVersion(query: Query, version: Version | undefined): Query {
  return version === undefined ? query : { ...query, version };
}

function withPresets(query: Query, presets: string[] | undefined): Query {
  return presets === undefined || presets.length === 0 ? query : { ...query, preset: presets.join(",") };
}
