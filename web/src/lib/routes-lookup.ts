// The lookup of an address against the server: the raw names a route holds (`routes.ts`) are asked for again, so the
// Labels a screen shows are the server's, never the address's; or what the address names is not there.

import { type ApiClient, ApiError } from "./api/client";
import type { Label } from "./api/types";
import type { Screen } from "./navigation";
import type { Route } from "./routes";

/** What an address names that is not there (any more), by raw strings, for the UI to say. */
export type Missing =
  | { kind: "missing-screen" }
  | { kind: "missing-template"; name: string }
  | { kind: "missing-fragment"; path: string }
  /** `gone`: registered, but its folder is missing from disk. */
  | { kind: "missing-project"; project: string; gone: boolean }
  | { kind: "missing-file"; project: string; file: string };

export function isMissing(found: Screen | Missing): found is Missing {
  return found.kind.startsWith("missing-");
}

/**
 * The screen a route names, with the server's Labels for its names, or what it names that is not there. Only GET
 * requests; an error other than "not found" is thrown for the UI to show.
 */
export async function screenOf(api: ApiClient, route: Route): Promise<Screen | Missing> {
  switch (route.kind) {
    case "library":
    case "compose":
    case "projects":
    case "new-template":
      return route;
    case "template":
    case "preview":
    case "edit-template":
      return templateScreen(api, route);
    case "fragment":
      return fragmentScreen(api, route.path);
    default:
      return projectScreen(api, route);
  }
}

async function templateScreen(api: ApiClient, route: Extract<Route, { name: string }>): Promise<Screen | Missing> {
  const { templates } = await api.listTemplates();
  const found = templates.find((template) => template.name.raw === route.name);
  return found === undefined ? { kind: "missing-template", name: route.name } : { ...route, name: found.name };
}

async function fragmentScreen(api: ApiClient, path: string): Promise<Screen | Missing> {
  try {
    return { kind: "fragment", path: (await api.getFragment(path)).path };
  } catch (error) {
    return missingFragment(error, path);
  }
}

function missingFragment(error: unknown, path: string): Missing {
  if (error instanceof ApiError && error.status === 404) {
    return { kind: "missing-fragment", path };
  }
  throw error;
}

async function projectScreen(api: ApiClient, route: Extract<Route, { project: string }>): Promise<Screen | Missing> {
  const { projects } = await api.listProjects();
  const found = projects.find((project) => project.path.raw === route.project);
  if (found === undefined || found.presence === "missing") {
    return { kind: "missing-project", project: route.project, gone: found !== undefined };
  }
  if (route.kind === "conflict") {
    return conflictScreen(api, found.path, route.file);
  }
  return { kind: route.kind, project: found.path };
}

async function conflictScreen(api: ApiClient, project: Label, file: string): Promise<Screen | Missing> {
  const status = await api.getProjectStatus(project.raw);
  const found = status.files.find((candidate) => candidate.path.raw === file);
  return found === undefined
    ? { kind: "missing-file", project: project.raw, file }
    : { kind: "conflict", project, file: found.path };
}
