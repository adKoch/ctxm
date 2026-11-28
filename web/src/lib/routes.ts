// Every screen's address, in the fragment (`#/project/<path>/local-diff`, `/incoming`, `/draft`): the server serves the page only at `/`,
// so a reload of any screen asks it for the same page (REQ-002 §2.1). An address holds raw names only, each one
// segment (`encodeURIComponent`, so a `/` in a name is `%2F`); the Labels a screen shows are the server's, looked up
// again when an address is opened (`screenOf`), never taken from the address. The token is never part of one.

import { type ApiClient, ApiError } from "./api/client";
import type { Label } from "./api/types";
import type { Screen } from "./navigation";

/** What an address names, by raw strings, before the server is asked for it. */
export type Route =
  | { kind: "library" }
  | { kind: "compose" }
  | { kind: "projects" }
  /** `version`: an earlier version, read-only; none for the latest. */
  | { kind: "template"; name: string; version?: string }
  | { kind: "preview"; name: string }
  | { kind: "new-template" }
  | { kind: "edit-template"; name: string }
  | { kind: "fragment"; path: string }
  | { kind: "project"; project: string }
  | { kind: "local-diff"; project: string }
  | { kind: "incoming"; project: string }
  | { kind: "draft"; project: string }
  | { kind: "conflict"; project: string; file: string };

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

/** The address (a fragment, `#/…`) of a screen. */
export function addressOf(screen: Screen | Route): string {
  switch (screen.kind) {
    case "library":
    case "compose":
    case "projects":
    case "new-template":
      return `#/${screen.kind}`;
    case "template":
      return templateAddress(screen);
    case "preview":
      return `#/template/${segment(screen.name)}/preview`;
    case "edit-template":
      return `#/template/${segment(screen.name)}/edit`;
    case "fragment":
      return `#/fragment/${segment(screen.path)}`;
    case "project":
      return `#/project/${segment(screen.project)}`;
    case "local-diff":
    case "incoming":
    case "draft":
      return `#/project/${segment(screen.project)}/${screen.kind}`;
    case "conflict":
      return `#/project/${segment(screen.project)}/conflict/${segment(screen.file)}`;
  }
}

/** The latest version has the template's own address; an earlier one adds `/version/<version>`. */
function templateAddress(screen: { name: string | Label; version?: string }): string {
  const own = `#/template/${segment(screen.name)}`;
  return screen.version === undefined ? own : `${own}/version/${segment(screen.version)}`;
}

function segment(name: string | Label): string {
  return encodeURIComponent(typeof name === "string" ? name : name.raw);
}

/** What an address (`location.hash`) names; `null` when it names no screen. No address is the library. */
export function routeAt(address: string): Route | null {
  if (address === "" || address === "#" || address === "#/") {
    return { kind: "library" };
  }
  const parts = address.startsWith("#/") ? segmentsOf(address.slice(2)) : null;
  return parts === null || parts.length > 4 ? null : routeOfSegments(parts);
}

/** The decoded segments; `null` for an empty one or a `%` that starts no UTF-8 sequence (no name of ours). */
function segmentsOf(path: string): string[] | null {
  try {
    const parts = path.split("/").map(decodeURIComponent);
    return parts.includes("") ? null : parts;
  } catch {
    return null;
  }
}

function routeOfSegments([kind, name, rest, file]: string[]): Route | null {
  if (name === undefined) {
    return isPlainKind(kind) ? { kind } : null;
  }
  if (kind === "template") {
    return templateRoute(name, rest, file);
  }
  if (kind === "project") {
    return projectRoute(name, rest, file);
  }
  return kind === "fragment" && rest === undefined ? { kind: "fragment", path: name } : null;
}

/** A screen whose address holds no name. */
function isPlainKind(kind: string | undefined): kind is "library" | "compose" | "projects" | "new-template" {
  return kind === "library" || kind === "compose" || kind === "projects" || kind === "new-template";
}

function templateRoute(name: string, rest: string | undefined, version: string | undefined): Route | null {
  if (rest === "version") {
    return version === undefined ? null : { kind: "template", name, version };
  }
  if (version !== undefined) {
    return null;
  }
  if (rest === undefined) {
    return { kind: "template", name };
  }
  if (rest === "edit") {
    return { kind: "edit-template", name };
  }
  return rest === "preview" ? { kind: "preview", name } : null;
}

function projectRoute(project: string, rest: string | undefined, file: string | undefined): Route | null {
  if (rest === undefined) {
    return { kind: "project", project };
  }
  if (rest === "conflict") {
    return file === undefined ? null : { kind: "conflict", project, file };
  }
  return file === undefined && isProjectPart(rest) ? { kind: rest, project } : null;
}

/** A project's screen whose address adds one fixed word to the project's. */
function isProjectPart(rest: string): rest is "local-diff" | "incoming" | "draft" {
  return rest === "local-diff" || rest === "incoming" || rest === "draft";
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
